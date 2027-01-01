//! Quem segura o quê. Sozinho, joga-se com o último aparelho usado. A dois, cada herói
//! tem o seu, escolhido antes de começar, e só obedece a ele.
use crate::game::{
    prologue::game::Game,
    rules::{MINE, RUDEUS},
    settings::{Buttons, Settings},
};
use bevy::{input::InputSystems, prelude::*};

/// O aparelho na mão de alguém.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Grip {
    #[default]
    Keys,
    Pad(Entity),
    /// Os dedos na tela.
    Touch,
}

impl Grip {
    /// Um controle que ainda não chegou. O primeiro que apertar algo ocupa o lugar.
    pub const VACANT: Self = Self::Pad(Entity::PLACEHOLDER);
}

/// Como se chamam as teclas do aparelho.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Gear {
    #[default]
    Keys,
    Xbox,
    Sony,
    Nintendo,
    Touch,
}

impl Gear {
    pub fn pad(self) -> bool {
        matches!(self, Self::Xbox | Self::Sony | Self::Nintendo)
    }
    pub fn touch(self) -> bool {
        self == Self::Touch
    }
    /// O botão que confirma nos menus. No Nintendo o A fica à direita, e não embaixo.
    pub fn ok(self) -> GamepadButton {
        if self == Self::Nintendo {
            GamepadButton::East
        } else {
            GamepadButton::South
        }
    }
    pub fn back(self) -> GamepadButton {
        if self == Self::Nintendo {
            GamepadButton::South
        } else {
            GamepadButton::East
        }
    }
}

impl Buttons {
    /// Os botões que se mostram para este controle: os escolhidos nas opções ou, no
    /// automático, os da marca dele.
    pub fn of(self, pad: &Gamepad) -> Gear {
        self.chosen().unwrap_or(match pad.vendor_id() {
            Some(0x054c) => Gear::Sony,
            Some(0x057e) => Gear::Nintendo,
            _ => Gear::Xbox,
        })
    }
    pub fn chosen(self) -> Option<Gear> {
        match self {
            Self::Auto => None,
            Self::Xbox => Some(Gear::Xbox),
            Self::PlayStation => Some(Gear::Sony),
            Self::Nintendo => Some(Gear::Nintendo),
        }
    }
}

#[derive(Resource, Clone, Debug, Default, PartialEq)]
pub struct Hands {
    /// O que existe além dos controles: teclado ou mouse, e tela de toque.
    pub typing: bool,
    pub touching: bool,
    /// A dois, o aparelho de cada herói, na ordem deles. Sozinho, nada.
    pub pair: Option<[Grip; 2]>,
    /// O último aparelho usado, por qualquer um.
    pub last: Grip,
    last_gear: Gear,
    gears: [Gear; 2],
    /// A escolha das opções, e os botões do controle que alguém usou por último.
    buttons: Buttons,
    pad_gear: Option<Gear>,
    /// Um controle em uso sumiu neste quadro: hora de pausar.
    pub fell: bool,
    /// A dois, de quem é o controle que está desligado.
    pub lost: Option<usize>,
    /// Quais dos dois estavam desligados no quadro passado.
    off: [bool; 2],
}

impl Hands {
    pub fn new(fingers: bool) -> Self {
        let last = if fingers { Grip::Touch } else { Grip::Keys };
        Self {
            typing: !fingers,
            touching: fingers,
            last,
            last_gear: if fingers { Gear::Touch } else { Gear::Keys },
            ..default()
        }
    }
    /// Tudo com que dá para jogar agora, com os controles no fim.
    pub fn devices(&self, pads: impl Iterator<Item = Entity>) -> Vec<Grip> {
        let own = [(self.typing, Grip::Keys), (self.touching, Grip::Touch)];
        let own = own.into_iter().filter(|g| g.0).map(|g| g.1);
        own.chain(pads.map(Grip::Pad)).collect()
    }
    /// Só há o dedo para jogar? A vila e os setores, ainda antigos, não o aceitam.
    pub fn bare(&self, pads: impl Iterator<Item = Entity>) -> bool {
        self.devices(pads) == [Grip::Touch]
    }
    /// O aparelho que não é controle, para quem vai jogar com o Rudeus.
    fn home(&self) -> Grip {
        let shared = self.pair.is_some_and(|p| p.contains(&Grip::Touch));
        if shared || self.touching && (self.last == Grip::Touch || !self.typing) {
            Grip::Touch
        } else {
            Grip::Keys
        }
    }
    /// Com o que se joga com este herói.
    pub fn grip(&self, who: usize) -> Grip {
        self.pair.map_or(self.last, |p| p[who])
    }
    pub fn gear(&self, who: usize) -> Gear {
        if self.pair.is_some() {
            self.gears[who]
        } else {
            self.last_gear
        }
    }
    /// Nos menus valem as teclas de quem mexeu por último.
    pub fn menu(&self) -> Gear {
        self.last_gear
    }
    /// Os botões do controle ligado, mesmo com o teclado em uso. Sem nenhum, os do Xbox.
    pub fn pad(&self) -> Gear {
        let other = self.buttons.chosen().or(self.pad_gear);
        other.unwrap_or(Gear::Xbox)
    }
    /// Os botões deste controle.
    pub fn brand(&self, pad: &Gamepad) -> Gear {
        self.buttons.of(pad)
    }
    /// A dois, de quem é este aparelho.
    pub fn owner(&self, grip: Grip) -> Option<usize> {
        self.pair?.iter().position(|g| *g == grip)
    }
    /// Quem mexeu por último joga com qual herói? Sozinho, com o que está em campo.
    pub fn actor(&self, g: &Game) -> usize {
        self.owner(self.last).unwrap_or(g.lead())
    }
    /// Fecha a dupla de aparelhos, ou a desfaz para jogar sozinho.
    pub fn seat(&mut self, pair: Option<[Grip; 2]>, pads: &Query<(Entity, &Gamepad)>) {
        self.pair = pair;
        self.lost = None;
        self.off = [false; 2];
        self.fell = false;
        self.name(pads);
    }
    /// Dupla sem ninguém ter escolhido: teclado ou toque com o Rudeus, o primeiro
    /// controle com a Mine.
    pub fn guess(&self, pads: &Query<(Entity, &Gamepad)>) -> [Grip; 2] {
        let first = pads.iter().map(|p| p.0).min();
        [self.home(), first.map_or(Grip::VACANT, Grip::Pad)]
    }
    fn name(&mut self, pads: &Query<(Entity, &Gamepad)>) {
        // Controle desligado guarda o nome que tinha.
        let buttons = self.buttons;
        let gear = |grip: Grip, old: Gear| match grip {
            Grip::Keys => Gear::Keys,
            Grip::Touch => Gear::Touch,
            Grip::Pad(e) => match pads.get(e) {
                Ok((_, pad)) => buttons.of(pad),
                Err(_) if old.pad() => buttons.chosen().unwrap_or(old),
                Err(_) => buttons.chosen().unwrap_or(Gear::Xbox),
            },
        };
        self.last_gear = gear(self.last, self.last_gear);
        let first = || pads.iter().min_by_key(|p| p.0).map(|p| buttons.of(p.1));
        self.pad_gear = match self.last {
            Grip::Pad(_) => Some(self.last_gear),
            _ => first().or(self.pad_gear),
        };
        if let Some(pair) = self.pair {
            self.gears = [0, 1].map(|i| gear(pair[i], self.gears[i]));
        }
    }
}

fn tapped(pad: &Gamepad) -> bool {
    pad.get_just_pressed().next().is_some()
}

/// Alavanca só conta bem inclinada, para folga não valer.
fn tilted(pad: &Gamepad) -> bool {
    pad.left_stick().length() > 0.5 || pad.right_stick().length() > 0.5
}

/// Anota o último aparelho usado, o controle que caiu e o que tomou o lugar dele.
pub fn track(
    keys: Res<ButtonInput<KeyCode>>,
    clicks: Res<ButtonInput<MouseButton>>,
    touches: Res<Touches>,
    pads: Query<(Entity, &Gamepad)>,
    settings: Option<Res<Settings>>,
    mut hands: ResMut<Hands>,
    mut leaning: Local<Vec<Entity>>,
) {
    let mut next = hands.clone();
    next.buttons = settings.map_or(default(), |s| s.buttons);
    let there = |grip: Grip| match grip {
        Grip::Keys | Grip::Touch => true,
        Grip::Pad(e) => pads.contains(e),
    };
    let typed =
        keys.get_just_pressed().next().is_some() || clicks.get_just_pressed().next().is_some();
    let touched = touches.any_just_pressed();
    next.typing |= typed;
    next.touching |= touched;
    let first = |on: &dyn Fn(Entity, &Gamepad) -> bool| {
        let used = pads.iter().filter(|p| on(p.0, p.1));
        used.map(|p| p.0).min()
    };
    // A dois, quem anda segura a alavanca o tempo todo, e isso não pode esconder o que o
    // outro aperta: ali ela só conta quando começa a se inclinar.
    let both = next.pair.is_some();
    let press = first(&|_, p| tapped(p));
    let lean = first(&|e, p| tilted(p) && !(both && leaning.contains(&e)));
    *leaning = pads.iter().filter(|p| tilted(p.1)).map(|p| p.0).collect();
    let used = press.or(lean.filter(|_| !both || !typed && !touched));
    let gone = |grip: Grip| grip != Grip::VACANT && !there(grip);
    next.fell = next.pair.is_none() && gone(next.last);
    if let Some(e) = used {
        next.last = Grip::Pad(e);
    } else if touched {
        next.last = Grip::Touch;
    } else if typed {
        next.last = Grip::Keys;
    } else if !there(next.last) {
        next.last = next.home();
    }
    if let Some(pair) = &mut next.pair {
        // Outro controle, de ninguém, ocupa o lugar do que caiu ao apertar um botão.
        // Primeiro o que o aviso da pausa cita.
        let spare = pads
            .iter()
            .filter(|p| !pair.contains(&Grip::Pad(p.0)) && tapped(p.1))
            .map(|p| p.0)
            .min();
        if let Some(e) = spare
            && let mut empty = hands.lost.into_iter().chain([MINE, RUDEUS])
            && let Some(i) = empty.find(|&i| !there(pair[i]))
        {
            pair[i] = Grip::Pad(e);
        }
        let off = pair.map(gone);
        // Só o quadro em que ele some pede a pausa.
        next.fell = (0..2).any(|i| off[i] && !hands.off[i]);
        next.off = off;
        next.lost = [RUDEUS, MINE].into_iter().find(|&i| off[i]);
    } else {
        next.lost = None;
    }
    next.name(&pads);
    hands.set_if_neq(next);
}

pub fn plugin(app: &mut App) {
    app.insert_resource(Hands::new(crate::game::settings::handheld()))
        .add_systems(PreUpdate, track.after(InputSystems));
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    fn world() -> World {
        let mut w = World::new();
        w.insert_resource(Hands::new(false));
        w.init_resource::<ButtonInput<KeyCode>>();
        w.init_resource::<ButtonInput<MouseButton>>();
        w.init_resource::<Touches>();
        w
    }
    fn press(w: &mut World, e: Entity) {
        let mut pad = w.get_mut::<Gamepad>(e).unwrap();
        pad.digital_mut().press(GamepadButton::South);
    }
    fn rest(w: &mut World, e: Entity) {
        let mut pad = w.get_mut::<Gamepad>(e).unwrap();
        pad.digital_mut().reset_all();
    }

    #[test]
    fn alone_the_last_device_plays() {
        let mut w = world();
        let pad = w.spawn(Gamepad::default()).id();
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(RUDEUS), Grip::Keys);
        press(&mut w, pad);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(RUDEUS), Grip::Pad(pad));
        assert_eq!(w.resource::<Hands>().gear(MINE), Gear::Xbox);
        rest(&mut w, pad);
        w.resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(RUDEUS), Grip::Keys);
    }

    #[test]
    fn the_buttons_follow_the_brand_or_the_choice() {
        let mut w = world();
        let pad = w.spawn(Gamepad::default()).id();
        press(&mut w, pad);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().menu(), Gear::Xbox);
        w.insert_resource(Settings {
            buttons: Buttons::Nintendo,
            ..default()
        });
        w.run_system_once(track).unwrap();
        let h = w.resource::<Hands>();
        assert_eq!((h.menu(), h.pad()), (Gear::Nintendo, Gear::Nintendo));
        // Quem volta ao teclado vê teclas, e o controle continua com os botões dele.
        rest(&mut w, pad);
        w.resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::KeyW);
        w.resource_mut::<Settings>().buttons = Buttons::PlayStation;
        w.run_system_once(track).unwrap();
        let h = w.resource::<Hands>();
        assert_eq!((h.menu(), h.pad()), (Gear::Keys, Gear::Sony));
    }

    #[test]
    fn together_each_one_keeps_the_own_device() {
        let mut w = world();
        let [a, b] = [0, 1].map(|_| w.spawn(Gamepad::default()).id());
        w.resource_mut::<Hands>().pair = Some([Grip::Pad(b), Grip::Pad(a)]);
        press(&mut w, a);
        w.run_system_once(track).unwrap();
        let h = w.resource::<Hands>();
        assert_eq!(h.grip(RUDEUS), Grip::Pad(b));
        assert_eq!(h.grip(MINE), Grip::Pad(a));
        assert_eq!(h.owner(h.last), Some(MINE));
        assert_eq!(h.owner(Grip::Keys), None);
    }

    #[test]
    fn together_a_held_stick_does_not_hide_the_other_player() {
        let mut w = world();
        let track = w.register_system(track);
        let [a, b] = [0, 1].map(|_| w.spawn(Gamepad::default()).id());
        w.resource_mut::<Hands>().pair = Some([Grip::Pad(a), Grip::Pad(b)]);
        let mut pad = w.get_mut::<Gamepad>(a).unwrap();
        pad.analog_mut().set(GamepadAxis::LeftStickX, 1.);
        w.run_system(track).unwrap();
        assert_eq!(w.resource::<Hands>().last, Grip::Pad(a));
        press(&mut w, b);
        w.run_system(track).unwrap();
        rest(&mut w, b);
        w.run_system(track).unwrap();
        assert_eq!(w.resource::<Hands>().last, Grip::Pad(b));
    }

    #[test]
    fn a_fallen_pad_pauses_once_and_another_takes_its_place() {
        let mut w = world();
        let [a, b] = [0, 1].map(|_| w.spawn(Gamepad::default()).id());
        w.resource_mut::<Hands>().pair = Some([Grip::Keys, Grip::Pad(a)]);
        w.run_system_once(track).unwrap();
        w.entity_mut(a).remove::<Gamepad>();
        w.run_system_once(track).unwrap();
        assert!(w.resource::<Hands>().fell);
        assert_eq!(w.resource::<Hands>().lost, Some(MINE));
        w.run_system_once(track).unwrap();
        assert!(!w.resource::<Hands>().fell);
        // O mesmo controle volta para o mesmo lugar.
        w.entity_mut(a).insert(Gamepad::default());
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().lost, None);
        // Ou outro assume.
        w.entity_mut(a).remove::<Gamepad>();
        w.run_system_once(track).unwrap();
        press(&mut w, b);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(MINE), Grip::Pad(b));
        assert_eq!(w.resource::<Hands>().lost, None);
    }

    #[test]
    fn only_a_finger_does_not_reach_the_village() {
        let pad = [Entity::PLACEHOLDER];
        assert!(Hands::new(true).bare([].into_iter()));
        assert!(!Hands::new(true).bare(pad.into_iter()));
        assert!(!Hands::new(false).bare([].into_iter()));
    }

    #[test]
    fn when_the_pad_falls_the_menus_go_back_to_the_finger() {
        let mut w = world();
        let track = w.register_system(track);
        let pad = w.spawn(Gamepad::default()).id();
        w.resource_mut::<Hands>().pair = Some([Grip::Touch, Grip::Pad(pad)]);
        press(&mut w, pad);
        w.run_system(track).unwrap();
        assert_eq!(w.resource::<Hands>().menu(), Gear::Xbox);
        w.entity_mut(pad).despawn();
        w.run_system(track).unwrap();
        let h = w.resource::<Hands>();
        assert!(h.fell && h.lost == Some(MINE));
        assert_eq!(h.menu(), Gear::Touch);
    }

    #[test]
    fn a_pad_that_arrives_late_gets_the_empty_seat() {
        let mut w = world();
        w.resource_mut::<Hands>().pair = Some([Grip::Keys, Grip::VACANT]);
        w.run_system_once(track).unwrap();
        assert!(!w.resource::<Hands>().fell);
        assert_eq!(w.resource::<Hands>().lost, None);
        let a = w.spawn(Gamepad::default()).id();
        press(&mut w, a);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(MINE), Grip::Pad(a));
    }

    #[test]
    fn with_both_off_the_next_pad_goes_to_who_the_notice_names() {
        let mut w = world();
        let [a, b, c] = [0, 1, 2].map(|_| w.spawn(Gamepad::default()).id());
        w.resource_mut::<Hands>().pair = Some([Grip::Pad(a), Grip::Pad(b)]);
        w.run_system_once(track).unwrap();
        for e in [a, b] {
            w.entity_mut(e).remove::<Gamepad>();
        }
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().lost, Some(RUDEUS));
        press(&mut w, c);
        w.run_system_once(track).unwrap();
        assert_eq!(w.resource::<Hands>().grip(RUDEUS), Grip::Pad(c));
        assert_eq!(w.resource::<Hands>().lost, Some(MINE));
    }
}
