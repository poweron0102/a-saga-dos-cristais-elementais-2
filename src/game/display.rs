//! Janela e ritmo de quadros: sincronia vertical, limite, tela cheia e a
//! escolha automática de qualidade na primeira execução.
use super::{GameState, PlayState, prologue::view::Stage, settings::Settings, tutorial::Run};
use bevy::{
    picking::PickingSettings,
    prelude::*,
    window::{MonitorSelection, PresentMode, WindowMode},
};
use std::collections::HashMap;
#[cfg(all(test, target_arch = "wasm32"))]
use std::time::Duration;
#[cfg(not(target_arch = "wasm32"))]
use std::time::{Duration, Instant};

pub struct DisplayPlugin;
impl Plugin for DisplayPlugin {
    fn build(&self, app: &mut App) {
        let app = app
            .init_resource::<Place>()
            .add_systems(Update, window.run_if(resource_changed::<Settings>))
            .add_systems(Update, pointer)
            .add_systems(
                Update,
                (
                    place,
                    (calibrate, relieve).run_if(|p: Res<Place>| p.room.is_some()),
                )
                    .chain(),
            );
        #[cfg(not(target_arch = "wasm32"))]
        app.add_systems(Last, limit);
        #[cfg(target_arch = "wasm32")]
        let _ = app;
    }
}

fn window(settings: Res<Settings>, window: Option<Single<&mut Window>>) {
    let Some(mut window) = window else {
        return;
    };
    let present = if settings.vsync {
        PresentMode::AutoVsync
    } else {
        PresentMode::AutoNoVsync
    };
    if window.present_mode != present {
        window.present_mode = present;
    }
    // Sem sincronia, um quadro a menos na fila encurta o atraso dos comandos. Com
    // ela, a folga de dois evita cair para 30 quadros num pico.
    let latency = (!settings.vsync).then_some(std::num::NonZero::<u32>::MIN);
    if window.desired_maximum_frame_latency != latency {
        window.desired_maximum_frame_latency = latency;
    }
    let mode = if settings.fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
}

/// Procurar o que está sob o mouse só faz sentido com um menu aberto.
fn pointer(state: Option<Res<State<PlayState>>>, mut picking: ResMut<PickingSettings>) {
    let menu = !super::simulating(state);
    if picking.is_enabled != menu {
        picking.is_enabled = menu;
    }
}

/// Segura o fim do quadro até o intervalo pedido. Dorme quase tudo e gira só no
/// último milissegundo, porque o sono do sistema não é exato.
#[cfg(not(target_arch = "wasm32"))]
fn limit(settings: Res<Settings>, mut last: Local<Option<Instant>>) {
    let now = Instant::now();
    if settings.fps_cap > 0
        && let Some(before) = *last
    {
        let goal = before + Duration::from_secs_f64(1. / f64::from(settings.fps_cap));
        if goal > now {
            let rest = goal - now;
            if rest > Duration::from_millis(2) {
                std::thread::sleep(rest - Duration::from_millis(1));
            }
            while Instant::now() < goal {
                std::hint::spin_loop();
            }
            *last = Some(goal);
            return;
        }
    }
    *last = Some(now);
}

/// Onde se joga agora, para medir o ritmo. Menus e telas paradas não contam.
#[derive(Resource, Default, PartialEq)]
struct Place {
    room: Option<u8>,
    /// Acabou de chegar ou de voltar: os primeiros quadros não representam o jogo.
    fresh: bool,
}

/// As áreas do prólogo, depois das salas da campanha.
const PROLOGUE: u8 = 100;

fn place(
    game: Res<State<GameState>>,
    state: Option<Res<State<PlayState>>>,
    run: Option<Res<Run>>,
    stage: Option<Res<Stage>>,
    mut place: ResMut<Place>,
) {
    let moving = run.as_ref().is_some_and(|r| r.pending.is_some());
    let room = match (game.get(), run, stage) {
        (GameState::Playing, Some(run), _) => super::simulating(state).then_some(run.room),
        (GameState::Prologue, _, Some(stage)) => {
            (!stage.halted).then(|| PROLOGUE + stage.game().kit.room as u8)
        }
        _ => None,
    };
    let fresh = moving || place.room.is_none();
    place.set_if_neq(Place { room, fresh });
}

/// Mede alguns segundos do jogo de verdade e desce a qualidade até caber em
/// 60 quadros por segundo. Roda uma vez, e nunca mexe em escolha manual.
fn calibrate(
    time: Res<Time<Real>>,
    place: Res<Place>,
    mut settings: ResMut<Settings>,
    mut samples: Local<Vec<f32>>,
    mut calm: Local<f32>,
) {
    use super::settings::Preset;
    if settings.measured || super::settings::sandboxed() {
        return;
    }
    if !Preset::LIST.contains(&settings.preset) {
        settings.measured = true;
        return;
    }
    if place.fresh {
        // Troca de sala e pipelines novos não representam o jogo.
        samples.clear();
        *calm = 0.;
    }
    *calm += time.delta_secs();
    if *calm < 2.5 {
        return;
    }
    samples.push(time.delta_secs());
    if samples.len() < 150 {
        return;
    }
    samples.sort_by(f32::total_cmp);
    let typical = samples[samples.len() * 7 / 10];
    samples.clear();
    *calm = 0.;
    let at = Preset::LIST
        .iter()
        .position(|p| *p == settings.preset)
        .unwrap_or(0);
    if typical > 1. / 52. && at > 0 {
        settings.apply(Preset::LIST[at - 1]);
        info!(
            "qualidade ajustada para {} ({:.1} ms por quadro)",
            settings.preset.name(),
            typical * 1000.
        );
    } else {
        settings.measured = true;
        settings.save();
    }
}

/// Memória do ajuste automático de resolução.
#[derive(Default)]
struct Watch {
    /// Opções escolhidas por quem joga, sem o alívio.
    base: Option<Settings>,
    room: u8,
    calm: f32,
    seen: f32,
    slow: f32,
    frames: u32,
    /// Tempo por quadro e alívio antes do primeiro passo nesta sala.
    before: Option<(f32, u32)>,
    /// Alívio que funcionou em cada sala. `None` quando baixar não adiantou.
    known: HashMap<u8, Option<u32>>,
}

/// Notebooks trocam de velocidade ao esquentar, então nenhum nível fixo serve
/// sempre. Quando o ritmo cai, baixa a resolução do 3D de 10 em 10 pontos.
fn relieve(
    time: Res<Time<Real>>,
    place: Res<Place>,
    mut settings: ResMut<Settings>,
    mut watch: Local<Watch>,
) {
    let Some(room) = place.room else { return };
    let base = Settings {
        relief: 0,
        ..settings.clone()
    };
    if watch.base.as_ref() != Some(&base) {
        // Mudança nas opções: recomeça da escolha de quem joga.
        *watch = Watch {
            base: Some(base),
            room,
            // Montar o mapa ou trocar os gráficos trava os primeiros quadros.
            calm: 2.,
            ..default()
        };
        if settings.relief > 0 {
            settings.relief = 0;
        }
        return;
    }
    if !settings.adaptive || !settings.measured {
        return;
    }
    let fresh = |w: &mut Watch, calm: f32| {
        (w.calm, w.seen, w.slow, w.frames) = (calm, 0., 0., 0);
    };
    if watch.room != room {
        // Sala nova: usa o que já se sabe dela ou tenta recuperar um passo.
        watch.room = room;
        watch.before = None;
        let relief = match watch.known.get(&room) {
            Some(k) => k.unwrap_or(0),
            None => settings.relief.saturating_sub(10),
        };
        if settings.relief != relief {
            settings.relief = relief;
        }
        fresh(&mut watch, 2.);
    }
    if place.fresh {
        fresh(&mut watch, 1.);
    }
    let dt = time.delta_secs();
    if watch.calm > 0. {
        watch.calm -= dt;
        return;
    }
    let goal = match settings.fps_cap {
        cap @ 1..60 => 1. / cap as f32,
        _ => 1. / 60.,
    };
    watch.seen += dt;
    watch.frames += 1;
    if dt > goal * 1.15 {
        watch.slow += dt;
    }
    if watch.seen < 1.5 {
        return;
    }
    let mean = watch.seen / watch.frames as f32;
    let struggling = watch.slow > watch.seen * 0.4;
    fresh(&mut watch, 0.4);
    if !struggling || watch.known.get(&room) == Some(&None) {
        return;
    }
    let (start, first) = *watch.before.get_or_insert((mean, settings.relief));
    let relief = settings.relief + 10;
    if relief >= first + 30 && mean > start * 0.93 {
        // Três passos sem melhora: o limite não é a placa de vídeo.
        settings.relief = first;
        watch.known.insert(room, None);
    } else if settings.scale.saturating_sub(relief) >= 50 {
        settings.relief = relief;
        watch.known.insert(room, Some(relief));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Roda o ajuste por alguns segundos. `cost` diz quanto dura cada quadro.
    fn play(room: u8, seconds: f32, cost: impl Fn(u32) -> f32, app: &mut App) -> u32 {
        app.world_mut().resource_mut::<Place>().room = Some(room);
        let mut left = seconds;
        while left > 0. {
            let dt = cost(app.world().resource::<Settings>().resolution());
            app.world_mut()
                .resource_mut::<Time<Real>>()
                .update_with_duration(Duration::from_secs_f32(dt));
            app.update();
            left -= dt;
        }
        app.world().resource::<Settings>().resolution()
    }

    fn app() -> App {
        let mut app = App::new();
        app.init_resource::<Time<Real>>()
            .init_resource::<Place>()
            .insert_resource(Settings {
                measured: true,
                ..default()
            })
            .add_systems(Update, relieve);
        app
    }

    #[test]
    fn resolution_drops_only_until_the_rhythm_holds() {
        let mut app = app();
        let cost = |r: u32| if r > 80 { 0.026 } else { 0.016 };
        assert_eq!(play(10, 30., cost, &mut app), 80);
        // Uma sala leve recupera um passo e não desce de novo.
        assert_eq!(play(11, 30., |_| 0.016, &mut app), 90);
        // De volta à pesada, usa direto o que já aprendeu.
        assert_eq!(play(10, 1., cost, &mut app), 80);
        app.world_mut().resource_mut::<Settings>().adaptive = false;
        assert_eq!(play(10, 5., cost, &mut app), 100);
    }

    #[test]
    fn resolution_returns_when_lowering_it_does_not_help() {
        let mut app = app();
        assert_eq!(play(10, 40., |_| 0.03, &mut app), 100);
        // Ritmo bom com teto de 30 quadros não é lentidão.
        app.world_mut().resource_mut::<Settings>().fps_cap = 30;
        assert_eq!(play(11, 20., |_| 0.034, &mut app), 100);
    }
}
