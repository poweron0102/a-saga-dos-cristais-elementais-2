//! Laboratório sem janela: roda o jogo num alvo fora da tela, executa um
//! roteiro curto, salva capturas e mede o custo de CPU e GPU por passe.
//!
//! `CRISTAIS_LAB="play 4; wait 60; shot /tmp/a.png; bench 240" cargo run --features lab`
use super::{GameState, camera::MainCamera, tutorial::Run};
use bevy::{
    audio::{GlobalVolume, Volume},
    camera::{ImageRenderTarget, NormalizedRenderTarget, RenderTarget},
    diagnostic::{Diagnostic, DiagnosticsStore},
    picking::pointer::{
        Location, PointerAction, PointerButton, PointerId, PointerInput, PointerLocation,
    },
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        diagnostic::RenderDiagnosticsPlugin,
        render_resource::{PollType, TextureFormat, TextureUsages},
        renderer::RenderDevice,
        view::screenshot::{Screenshot, save_to_disk},
    },
    time::TimeUpdateStrategy,
    window::{PrimaryWindow, WindowResolution},
};
use std::{
    collections::VecDeque,
    path::PathBuf,
    time::{Duration, Instant},
};

pub fn requested() -> Option<String> {
    std::env::var("CRISTAIS_LAB").ok()
}

/// Pontos da imagem e quantos deles cabem num ponto lógico: `1800x810@2` é um celular
/// de 900×405 com a tela duas vezes mais densa.
fn resolution() -> (UVec2, f32) {
    std::env::var("CRISTAIS_LAB_SIZE")
        .ok()
        .and_then(|s| {
            let (size, dense) = s.split_once('@').unwrap_or((&s, "1"));
            let (w, h) = size.split_once('x')?;
            let size = UVec2::new(w.parse().ok()?, h.parse().ok()?);
            Some((size, dense.parse().ok()?))
        })
        .unwrap_or((UVec2::new(1280, 720), 1.))
}

#[derive(Resource)]
struct Script {
    steps: VecDeque<String>,
    wait: u32,
    samples: Vec<f32>,
    bench: u32,
    held: Vec<KeyCode>,
    /// Pasta, quadro atual e total da gravação em curso.
    film: Option<(PathBuf, u32, u32)>,
    sluice: Option<u32>,
    last: Instant,
}

/// Tempo de CPU do passo fixo e do mundo principal, somado entre medições.
#[derive(Resource)]
struct Clock {
    fixed: Instant,
    frame: Instant,
    steps: (f32, u32),
    frames: (f32, u32),
}

#[derive(Resource)]
struct Target(ImageRenderTarget);

/// Controle de mentira, na ordem em que foi ligado.
#[derive(Component)]
struct Toy(usize);

pub struct LabPlugin(pub String);
impl Plugin for LabPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(RenderDiagnosticsPlugin)
            .insert_resource(GlobalVolume::new(Volume::SILENT))
            .add_systems(
                Startup,
                // O protótipo de relevo roda sem a campanha.
                |cinema: Option<ResMut<super::campaign::script::Cinema>>| {
                    if let Some(mut cinema) = cinema {
                        cinema.instant = true;
                    }
                },
            )
            .insert_resource(Script {
                steps: self
                    .0
                    .split(';')
                    .map(|s| s.trim().to_owned())
                    .filter(|s| !s.is_empty())
                    .collect(),
                wait: 30,
                samples: vec![],
                bench: 0,
                held: vec![],
                film: None,
                sluice: None,
                last: Instant::now(),
            })
            .insert_resource(Clock {
                fixed: Instant::now(),
                frame: Instant::now(),
                steps: (0., 0),
                frames: (0., 0),
            })
            .add_systems(FixedFirst, |mut c: ResMut<Clock>| c.fixed = Instant::now())
            .add_systems(FixedLast, |mut c: ResMut<Clock>| {
                c.steps.0 += c.fixed.elapsed().as_secs_f32() * 1000.;
                c.steps.1 += 1;
            })
            .add_systems(First, |mut c: ResMut<Clock>| c.frame = Instant::now())
            .add_systems(PreStartup, window)
            // Depois de `quality`, que troca as câmeras em PostUpdate.
            .add_systems(
                Last,
                (retarget, advance)
                    .chain()
                    .after(bevy::picking::input::deactivate_touch_pointers),
            );
        // Com `CRISTAIS_LAB_LIVRE=1` os quadros não esperam a placa de vídeo, como
        // no jogo aberto numa janela: é a medida certa para o `bench`.
        if std::env::var_os("CRISTAIS_LAB_LIVRE").is_none()
            && let Some(render) = app.get_sub_app_mut(RenderApp)
        {
            render.add_systems(
                Render,
                (|device: Res<RenderDevice>| {
                    let _ = device.poll(PollType::wait_indefinitely());
                })
                .in_set(RenderSystems::Cleanup),
            );
        }
    }
}

fn window(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let (size, dense) = resolution();
    commands.spawn((
        Window {
            resolution: WindowResolution::new(size.x, size.y).with_scale_factor_override(dense),
            ..default()
        },
        PrimaryWindow,
    ));
    let mut image = Image::new_target_texture(size.x, size.y, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    commands.insert_resource(Target(ImageRenderTarget {
        handle: images.add(image),
        scale_factor: dense,
    }));
}

fn retarget(
    mut commands: Commands,
    target: Res<Target>,
    cameras: Query<(Entity, &RenderTarget), (With<Camera>, Changed<RenderTarget>)>,
) {
    for (e, current) in &cameras {
        if matches!(current, RenderTarget::Window(_)) {
            commands
                .entity(e)
                .insert(RenderTarget::Image(target.0.clone()));
        }
    }
}

fn advance(world: &mut World) {
    let mut clock = world.resource_mut::<Clock>();
    clock.frames.0 += clock.frame.elapsed().as_secs_f32() * 1000.;
    clock.frames.1 += 1;
    let mut script = world.remove_resource::<Script>().unwrap();
    let now = Instant::now();
    let frame = (now - script.last).as_secs_f32() * 1000.;
    script.last = now;
    script.sluice = match script.sluice {
        Some(0) => {
            world.resource_mut::<Run>().drained = true;
            super::campaign::terrain::drain(&mut world.resource_mut::<super::maps::Terrain>());
            None
        }
        left => left.map(|n| n - 1),
    };
    if script.bench > 0 {
        script.samples.push(frame);
        script.bench -= 1;
        if script.bench == 0 {
            report(world, &mut script.samples);
        }
    } else if script.wait > 0 {
        script.wait -= 1;
    } else if let Some((dir, at, total)) = script.film.take() {
        let image = RenderTarget::Image(world.resource::<Target>().0.clone());
        world
            .spawn(Screenshot(image))
            .observe(save_to_disk(dir.join(format!("{at:04}.png"))));
        if at + 1 < total {
            script.film = Some((dir, at + 1, total));
        } else {
            world.insert_resource(TimeUpdateStrategy::Automatic);
            script.wait = 10;
        }
    } else if let Some(step) = script.steps.pop_front() {
        let (name, arg) = step.split_once(' ').unwrap_or((&step, ""));
        match name {
            "wait" => script.wait = arg.parse().unwrap_or(30),
            "bench" => {
                script.bench = arg.parse().unwrap_or(240);
                let mut clock = world.resource_mut::<Clock>();
                (clock.steps, clock.frames) = ((0., 0), (0., 0));
                if let Some(mut stage) = world.get_resource_mut::<super::prologue::view::Stage>() {
                    stage.meter.ticks.clear();
                }
            }
            "shot" => {
                let image = RenderTarget::Image(world.resource::<Target>().0.clone());
                world
                    .spawn(Screenshot(image))
                    .observe(save_to_disk(PathBuf::from(arg)));
                script.wait = 6;
            }
            // filme <quadros> <pasta>: um PNG por quadro, com o relógio do jogo
            // preso a 30 quadros por segundo.
            "filme" => {
                let (n, dir) = arg.split_once(' ').unwrap_or((arg, "."));
                script.film = Some((dir.into(), 0, n.parse().unwrap_or(90)));
                world.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                    1. / 30.,
                )));
            }
            // ritmo <n>: cada quadro vale 1/n de segundo. Sem número, volta ao normal.
            "ritmo" => {
                world.insert_resource(match arg.parse::<f64>() {
                    Ok(n) => TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(1. / n)),
                    Err(_) => TimeUpdateStrategy::Automatic,
                });
            }
            // comporta <quadros>: seca o canal depois dessa espera, para cair no
            // meio de um filme.
            "comporta" => script.sluice = Some(arg.parse().unwrap_or(0)),
            // mapa <ordem>: muda a vista do protótipo de relevo (CRISTAIS_MAPA=1).
            // As ordens estão em `visuals::relief::View::order`.
            "mapa" => {
                world
                    .resource_mut::<super::visuals::relief::View>()
                    .order(arg);
                script.wait = 8;
            }
            // mine <ordem>: dirige o protótipo da Mine (CRISTAIS_MINE=1). As ordens
            // estão em `visuals::mine::demo::Stage::order`.
            "mine" => world
                .resource_mut::<super::visuals::mine::demo::Stage>()
                .order(arg),
            // elenco <ordem>: dirige a vitrine dos bonecos (CRISTAIS_ELENCO=1). As
            // ordens estão em `visuals::cast::Cast::order`.
            "elenco" => world
                .resource_mut::<super::visuals::cast::Cast>()
                .order(arg),
            // clique <x> <y>, arrasta <x> <y> <x> <y> e rola <x> <y> <passos>:
            // o mouse sobre a interface, em pixels da tela.
            "clique" | "arrasta" | "rola" => {
                let n: Vec<f32> = arg.split(' ').filter_map(|s| s.parse().ok()).collect();
                script.steps.push_front(match (name, n.as_slice()) {
                    ("clique", [x, y]) => format!("arrasta {x} {y} {x} {y}"),
                    ("rola", [x, y, by]) => {
                        point(world, Vec2::new(*x, *y), None);
                        script.wait = 2;
                        format!("_rola {x} {y} {by}")
                    }
                    (_, [x, y, to_x, to_y]) => {
                        point(world, Vec2::new(*x, *y), None);
                        script.wait = 2;
                        format!("_aperta {x} {y} {to_x} {to_y}")
                    }
                    _ => {
                        error!("faltam números: {step}");
                        "wait 1".into()
                    }
                });
            }
            "_rola" | "_aperta" | "_solta" => {
                use bevy::input::{mouse::MouseScrollUnit, touch::TouchPhase};
                let n: Vec<f32> = arg.split(' ').filter_map(|s| s.parse().ok()).collect();
                let at = Vec2::new(n[0], n[1]);
                let left = PointerButton::Primary;
                match name {
                    "_aperta" => {
                        let to = Vec2::new(n[2], n[3]);
                        point(world, at, Some(PointerAction::Press(left)));
                        if to != at {
                            point(world, to, Some(PointerAction::Move { delta: to - at }));
                        }
                        script.steps.push_front(format!("_solta {} {}", to.x, to.y));
                    }
                    "_solta" => point(world, at, Some(PointerAction::Release(left))),
                    _ => {
                        let scroll = PointerAction::Scroll {
                            unit: MouseScrollUnit::Line,
                            x: 0.,
                            y: n[2],
                            phase: TouchPhase::Moved,
                        };
                        point(world, at, Some(scroll));
                    }
                }
                script.wait = 3;
            }
            // limpo: esconde a interface e a dupla, para comparar só o cenário.
            "limpo" => {
                let mut ui =
                    world.query_filtered::<&mut Visibility, (With<Node>, Without<ChildOf>)>();
                for mut vis in ui.iter_mut(world) {
                    *vis = Visibility::Hidden;
                }
            }
            "play" => {
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Playing);
                script.wait = 5;
                script.steps.push_front(format!("room {arg}"));
            }
            // prologo <área 1..8> [leve|normal|dificil] [robo]: abre o prólogo ali,
            // com o que a dupla teria. O robô joga no lugar de quem joga.
            // prologo bench [vezes]: o mapa gigante, com o prólogo repetido.
            // prologo cidade|taverna|oficina|porao [livre]: a cidade que vem depois dele. Com
            // `livre`, a chegada já passou.
            "prologo" => {
                use super::prologue::{
                    bench, city,
                    kit::{Kit, Level},
                    view::Opening,
                };
                let words: Vec<&str> = arg.split_whitespace().collect();
                let level = match () {
                    () if words.contains(&"leve") => Level::Easy,
                    () if words.contains(&"dificil") => Level::Hard,
                    () => Level::Normal,
                };
                let number = |i: usize| words.get(i).and_then(|n| n.parse::<usize>().ok());
                let kit = if words.first() == Some(&"bench") {
                    bench::set_times(number(1).unwrap_or(5));
                    bench::kit(level)
                } else if let Some(n) = words.first().and_then(|w| {
                    let all = ["cidade", "taverna", "oficina", "porao"];
                    all.iter().position(|a| a == w)
                }) {
                    let mut kit = Kit::arriving(city::TOWN + n, level);
                    // Depois da conversa na taverna, com as missões por pedir.
                    kit.errands.settled = words.contains(&"livre");
                    kit
                } else {
                    Kit::arriving(number(0).unwrap_or(1).saturating_sub(1), level)
                };
                world.insert_resource(Opening {
                    kit: Some(kit),
                    coop: words.contains(&"dupla"),
                    robot: words.contains(&"robo"),
                });
                world
                    .resource_mut::<NextState<GameState>>()
                    .set(GameState::Prologue);
                script.wait = 5;
            }
            // idioma <código>: muda a língua, como nas opções. Os códigos estão em `lang.rs`.
            "idioma" => {
                use super::{lang::Lang, settings::Settings};
                world.resource_mut::<Settings>().language = Lang::find(arg).unwrap_or_else(|| {
                    error!("não há a língua {arg}");
                    Lang::default()
                });
                script.wait = 2;
            }
            // cristais <n>: quantos setores já foram vencidos.
            "cristais" => {
                let n: usize = arg.parse().unwrap_or(0);
                let mut p = world.resource_mut::<super::campaign::Progress>();
                p.tutorial = true;
                for (i, s) in super::campaign::Sector::ALL.into_iter().enumerate().take(n) {
                    p.crystals[i] = true;
                    p.cleared.extend(s.first()..s.first() + 4);
                }
                p.fragments = 40 * n as u32;
            }
            // cenas: deixa as cenas rodarem. Sem isso elas são puladas.
            "cenas" => {
                world
                    .resource_mut::<super::campaign::script::Cinema>()
                    .instant = false;
            }
            // olhar <x> <z> <altura>
            "olhar" => {
                let n: Vec<f32> = arg.split(' ').filter_map(|s| s.parse().ok()).collect();
                world.resource_mut::<super::camera::Framing>().0 =
                    n.get(2).map(|h| (Vec2::new(n[0], n[1]), *h));
            }
            // heroi <x> <z>: leva a dupla até lá.
            "heroi" => {
                let n: Vec<f32> = arg.split(' ').filter_map(|s| s.parse().ok()).collect();
                let mut q = world.query_filtered::<&mut Transform, With<super::heroes::Hero>>();
                for (i, mut t) in q.iter_mut(world).enumerate() {
                    t.translation = Vec3::new(n[0] + i as f32 * 1.6, 0., n[1]);
                }
            }
            // piloto: o jogo controla os dois heróis.
            "piloto" => {
                world
                    .resource_mut::<super::heroes::companion_ai::Autopilot>()
                    .0 = true;
            }
            // filma <ordem>: no prólogo, para a câmera de perto e os atos da Caldeira.
            // As ordens estão em `prologue::view::Stage::film`.
            "filma" => {
                if let Some(mut stage) = world.get_resource_mut::<super::prologue::view::Stage>() {
                    stage.film(arg);
                }
            }
            // tecla <nome>: um toque curto, como o de quem joga.
            "tecla" => {
                script.steps.push_front("solta".into());
                hold(world, &mut script, arg);
            }
            // prende <nomes>: aperta e segura até `solta`.
            "prende" => {
                for name in arg.split(' ') {
                    hold(world, &mut script, name);
                }
            }
            "solta" => {
                for code in std::mem::take(&mut script.held) {
                    press(world, code, false);
                }
                script.wait = 2;
            }
            // controle [sony|nintendo]: liga mais um controle de mentira. O primeiro é o 0.
            // desliga [n] e religa [n] [sony|nintendo]: tira e devolve o controle n.
            "controle" | "desliga" | "religa" => {
                use bevy::input::gamepad::{GamepadConnection, GamepadConnectionEvent};
                let e = if name == "controle" {
                    let n = world.query::<&Toy>().iter(world).count();
                    world.spawn(Toy(n)).id()
                } else {
                    let n = arg.split(' ').next().and_then(|n| n.parse().ok());
                    toy(world, n.unwrap_or(0))
                };
                let connection = if name == "desliga" {
                    GamepadConnection::Disconnected
                } else {
                    GamepadConnection::Connected {
                        name: "Laboratório".into(),
                        vendor_id: match arg.split(' ').next_back() {
                            Some("sony") => Some(0x054c),
                            Some("nintendo") => Some(0x057e),
                            _ => None,
                        },
                        product_id: None,
                    }
                };
                world.write_message(GamepadConnectionEvent::new(e, connection));
                script.wait = 3;
            }
            // guia [vila|dupla]: abre a tela de controles.
            "guia" => {
                use super::ui::guide::{Book, Open};
                world.resource_mut::<Open>().0 = Some(match arg {
                    "vila" => Book::Village,
                    arg => Book::Prologue {
                        coop: arg == "dupla",
                    },
                });
                script.wait = 6;
            }
            // botoes <0..3>: de que controle são os botões: automático, Xbox, PlayStation
            // e Nintendo.
            "botoes" => {
                let n: usize = arg.parse().unwrap_or(0);
                world.resource_mut::<super::settings::Settings>().buttons =
                    super::settings::Buttons::ALL[n.min(3)];
            }
            // botao <nome> [n]: um toque no controle n. aperta e larga: segurar e soltar.
            "botao" | "aperta" | "larga" => {
                use bevy::input::gamepad::{RawGamepadButtonChangedEvent, RawGamepadEvent};
                let (word, n) = arg.split_once(' ').unwrap_or((arg, "0"));
                let e = toy(world, n.parse().unwrap_or(0));
                let value = if name == "larga" { 0. } else { 1. };
                let event = RawGamepadButtonChangedEvent::new(e, knob(word), value);
                world.write_message(RawGamepadEvent::Button(event));
                if name == "botao" {
                    script.steps.push_front(format!("larga {arg}"));
                }
                script.wait = 2;
            }
            // eixo <lx|ly|rx|ry> <-1..1> [n]: inclina uma alavanca.
            "eixo" => {
                use bevy::input::gamepad::{
                    GamepadAxis, RawGamepadAxisChangedEvent, RawGamepadEvent,
                };
                let words: Vec<&str> = arg.split_whitespace().collect();
                let number = |i: usize| words.get(i).and_then(|w| w.parse::<f32>().ok());
                let e = toy(world, number(2).unwrap_or(0.) as usize);
                let axis = match words.first() {
                    Some(&"lx") => GamepadAxis::LeftStickX,
                    Some(&"ly") => GamepadAxis::LeftStickY,
                    Some(&"rx") => GamepadAxis::RightStickX,
                    _ => GamepadAxis::RightStickY,
                };
                let event = RawGamepadAxisChangedEvent::new(e, axis, number(1).unwrap_or(0.));
                world.write_message(RawGamepadEvent::Axis(event));
                script.wait = 2;
            }
            // dedo <n> <x> <y>: põe o dedo n ali, ou o arrasta até lá, em unidades da
            // interface. dedo <n> solta: tira ele da tela.
            "dedo" => {
                let words: Vec<&str> = arg.split_whitespace().collect();
                let n: u64 = words.first().and_then(|w| w.parse().ok()).unwrap_or(1);
                let at = words.get(1).zip(words.get(2)).and_then(|(x, y)| {
                    let zoom = world.resource::<bevy::ui::UiScale>().0;
                    Some(Vec2::new(x.parse().ok()?, y.parse().ok()?) * zoom)
                });
                finger(world, n, at);
                script.wait = 2;
            }
            // quem <teclado|toque|n> <teclado|toque|n>: a dois, com o que se joga com o
            // Rudeus e com a Mine.
            "quem" => {
                use super::prologue::view::hands::{Grip, Hands};
                let pair: Vec<Grip> = arg
                    .split_whitespace()
                    .map(|w| match w.parse() {
                        Ok(n) => Grip::Pad(toy(world, n)),
                        Err(_) if w == "toque" => Grip::Touch,
                        Err(_) => Grip::Keys,
                    })
                    .collect();
                let mut hands = world.resource_mut::<Hands>();
                // Só existem os aparelhos citados, como num celular sem teclado.
                hands.typing = pair.contains(&Grip::Keys);
                hands.touching = pair.contains(&Grip::Touch);
                hands.pair = Some([pair[0], pair[1]]);
                script.wait = 2;
            }
            // cursor [x y]: põe o mouse ali, ou tira ele da janela.
            "cursor" => {
                let n: Vec<f32> = arg.split(' ').filter_map(|s| s.parse().ok()).collect();
                let at = (n.len() == 2).then(|| Vec2::new(n[0], n[1]));
                let mut q = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
                q.single_mut(world).unwrap().set_cursor_position(at);
            }
            // diz <rótulo>: escreve no terminal como está a partida do prólogo.
            "diz" => println!("DIZ {arg} | {}", super::prologue::view::report(world)),
            "passo" => {
                world.resource_mut::<Run>().step = arg.parse().unwrap_or(0);
                world.resource_mut::<Run>().started = false;
            }
            // auto: liga o ajuste automático, que no laboratório começa parado.
            "auto" => world.resource_mut::<super::settings::Settings>().measured = true,
            // dupla: dois jogadores no mesmo teclado e controle.
            "dupla" => world.insert_resource(super::intent::ControlMode::LocalCoop),
            // nivel <0..4>: predefinição gráfica, de Mínimo a Ultra.
            "nivel" => {
                let n: usize = arg.parse().unwrap_or(2);
                let mut settings = world.resource_mut::<super::settings::Settings>();
                let scale = settings.scale;
                settings.apply(super::settings::Preset::LIST[n.min(4)]);
                let chosen = std::mem::replace(&mut settings.scale, scale);
                script.steps.push_front(format!("escala {chosen}"));
            }
            // escala <25..100>: resolução do 3D, pelo mesmo caminho do jogo.
            "escala" => {
                world.resource_mut::<super::settings::Settings>().scale =
                    arg.parse().unwrap_or(100);
                let mut q = world.query_filtered::<&mut RenderTarget, With<MainCamera>>();
                for mut target in q.iter_mut(world) {
                    *target = RenderTarget::Window(bevy::window::WindowRef::Primary);
                }
                script.wait = 8;
            }
            // model <nome> <altura em unidades> <pose>
            "model" => {
                let mut words = arg.split_whitespace();
                let name = words.next().unwrap_or("rudeus").to_owned();
                let height = words.next().and_then(|h| h.parse().ok()).unwrap_or(3.2);
                let pose = words.next().unwrap_or("").to_owned();
                world.insert_resource(super::visuals::gallery::Showcase { name, height, pose });
                script.wait = 12;
            }
            "room" => world.resource_mut::<Run>().pending = arg.parse().ok(),
            _ => error!("passo desconhecido: {step}"),
        }
    } else {
        world.write_message(AppExit::Success);
    }
    world.insert_resource(script);
}

fn toy(world: &mut World, n: usize) -> Entity {
    let mut q = world.query::<(Entity, &Toy)>();
    let found = q.iter(world).find(|t| t.1.0 == n);
    found.expect("esse controle não foi ligado").0
}

fn knob(name: &str) -> GamepadButton {
    use GamepadButton::*;
    match name {
        "a" => South,
        "b" => East,
        "x" => West,
        "y" => North,
        "lb" => LeftTrigger,
        "rb" => RightTrigger,
        "lt" => LeftTrigger2,
        "rt" => RightTrigger2,
        "l3" => LeftThumb,
        "r3" => RightThumb,
        "cima" => DPadUp,
        "baixo" => DPadDown,
        "esquerda" => DPadLeft,
        "direita" => DPadRight,
        "select" => Select,
        "start" => Start,
        _ => panic!("botão desconhecido: {name}"),
    }
}

fn hold(world: &mut World, script: &mut Script, name: &str) {
    use KeyCode::*;
    let code = match name {
        "enter" => Enter,
        "esc" => Escape,
        "tab" => Tab,
        "espaco" => Space,
        "e" => KeyE,
        "g" => KeyG,
        "f" => KeyF,
        "j" => KeyJ,
        "k" => KeyK,
        "m" => KeyM,
        "x" => KeyX,
        "z" => KeyZ,
        "c" => KeyC,
        "v" => KeyV,
        "h" => KeyH,
        "q" => KeyQ,
        "r" => KeyR,
        "t" => KeyT,
        "u" => KeyU,
        "w" => KeyW,
        "a" => KeyA,
        "s" => KeyS,
        "d" => KeyD,
        "1" => Digit1,
        "2" => Digit2,
        "3" => Digit3,
        "4" => Digit4,
        "cima" => ArrowUp,
        "baixo" => ArrowDown,
        "esquerda" => ArrowLeft,
        "direita" => ArrowRight,
        "ponto" => Period,
        _ => F1,
    };
    press(world, code, true);
    script.wait = 2;
    script.held.push(code);
}

/// Põe o mouse num ponto da imagem do laboratório. Sem ação, só o move até lá.
fn point(world: &mut World, position: Vec2, action: Option<PointerAction>) {
    let location = Location {
        target: NormalizedRenderTarget::Image(world.resource::<Target>().0.clone()),
        position,
    };
    let action = action.unwrap_or(PointerAction::Move { delta: Vec2::ONE });
    world.write_message(PointerInput::new(PointerId::Mouse, location, action));
}

/// Um dedo de mentira encosta, anda ou, sem lugar, sai da tela.
fn finger(world: &mut World, id: u64, at: Option<Vec2>) {
    use bevy::input::touch::{TouchInput, TouchPhase, Touches};
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .expect("janela do laboratório");
    let old = world.resource::<Touches>().get_pressed(id);
    let old = old.map(|t| t.position());
    let (phase, position) = match (at, old) {
        (Some(p), Some(_)) => (TouchPhase::Moved, p),
        (Some(p), None) => (TouchPhase::Started, p),
        (None, Some(p)) => (TouchPhase::Ended, p),
        (None, None) => return,
    };
    world.write_message(TouchInput {
        phase,
        position,
        window,
        force: None,
        id,
    });
    // Os menus ouvem os ponteiros, e o do Bevy procura a janela, que aqui não existe.
    let location = Location {
        target: NormalizedRenderTarget::Image(world.resource::<Target>().0.clone()),
        position,
    };
    let pointer = PointerId::Touch(id);
    let action = match phase {
        TouchPhase::Started => {
            world.spawn((pointer, PointerLocation::new(location.clone())));
            PointerAction::Press(PointerButton::Primary)
        }
        TouchPhase::Moved => PointerAction::Move {
            delta: position - old.unwrap_or(position),
        },
        _ => PointerAction::Release(PointerButton::Primary),
    };
    world.write_message(PointerInput::new(pointer, location, action));
}

fn press(world: &mut World, key_code: KeyCode, down: bool) {
    use bevy::input::{
        ButtonState,
        keyboard::{Key, KeyboardInput},
    };
    let window = world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .single(world)
        .expect("janela do laboratório");
    world.write_message(KeyboardInput {
        key_code,
        logical_key: Key::Unidentified(bevy::input::keyboard::NativeKey::Unidentified),
        text: None,
        repeat: false,
        window,
        state: if down {
            ButtonState::Pressed
        } else {
            ButtonState::Released
        },
    });
}

fn report(world: &mut World, samples: &mut Vec<f32>) {
    samples.sort_by(f32::total_cmp);
    let n = samples.len();
    let mean = samples.iter().sum::<f32>() / n as f32;
    let entities = world.query::<Entity>().iter(world).count();
    let meshes = world.query::<&Mesh3d>().iter(world).count();
    let lights = world.query::<&PointLight>().iter(world).count();
    println!(
        "BENCH quadro médio {mean:.2} ms ({:.0} fps)  p50 {:.2}  p95 {:.2}  p99 {:.2}  |  entidades {entities}  malhas {meshes}  luzes {lights}",
        1000. / mean,
        samples[n / 2],
        samples[n * 95 / 100],
        samples[n * 99 / 100]
    );
    let clock = world.resource::<Clock>();
    let mean = |(sum, n): (f32, u32)| sum / n.max(1) as f32;
    println!(
        "  CPU: mundo principal {:.2} ms por quadro, passo fixo {:.2} ms por passo ({} passos)",
        mean(clock.frames),
        mean(clock.steps),
        clock.steps.1
    );
    if let Some(stage) = world.get_resource::<super::prologue::view::Stage>() {
        stage.print_bench_stats();
    }
    let settings = world.resource::<super::settings::Settings>();
    println!("  resolução do 3D em {} %", settings.resolution());
    let store = world.resource::<DiagnosticsStore>();
    let mut gpu: Vec<(String, f64)> = store
        .iter()
        .filter_map(|d: &Diagnostic| {
            let path = d.path().as_str().to_owned();
            Some((path, d.average()?))
        })
        .filter(|(p, _)| p.contains("elapsed"))
        .collect();
    gpu.sort_by(|a, b| b.1.total_cmp(&a.1));
    for (path, ms) in gpu.iter().take(16) {
        println!("  {ms:8.3} ms  {path}");
    }
    samples.clear();
}
