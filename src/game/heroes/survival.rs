use super::super::decay;
use bevy::prelude::*;

#[derive(Component, Debug)]
pub struct Vitality {
    pub hp: f32,
    pub max: f32,
    pub downed: Option<f32>,
    pub revive: f32,
    pub grace: f32,
    pub heal_cd: f32,
    /// Parceiro da IA: sofre metade de golpes em área e do terreno.
    pub soft: bool,
}

impl Vitality {
    pub fn new(max: f32) -> Self {
        Self {
            hp: max,
            max,
            downed: None,
            revive: 0.,
            grace: 0.,
            heal_cd: 0.,
            soft: false,
        }
    }

    pub fn tick(&mut self, dt: f32) {
        decay(&mut self.grace, dt);
        decay(&mut self.heal_cd, dt);
        if let Some(t) = &mut self.downed {
            decay(t, dt);
        }
    }

    pub fn hurt(&mut self, amount: f32) {
        if self.downed.is_some() || self.grace > 0. {
            return;
        }
        self.hp = (self.hp - amount).max(0.);
        self.grace = 0.38;
        if self.hp == 0. {
            self.downed = Some(20.);
        }
    }

    /// Dano de marcas no chão e do terreno.
    pub fn scorch(&mut self, amount: f32) {
        self.hurt(if self.soft { amount * 0.5 } else { amount });
    }

    pub fn rescue(&mut self, held: bool, dt: f32) -> bool {
        if self.downed.is_none() {
            return false;
        }
        if !held {
            self.revive = 0.;
            return false;
        }
        self.revive += dt;
        if self.revive < 1.2 {
            return false;
        }
        self.stand(0.10);
        true
    }

    /// Levanta com uma fração da vida.
    pub fn stand(&mut self, part: f32) {
        self.hp = self.max * part;
        self.downed = None;
        self.revive = 0.;
        self.grace = 2.5;
    }

    pub fn recover(&mut self, points: f32) -> bool {
        if self.downed.is_some() || self.hp >= self.max {
            return false;
        }
        self.hp = (self.hp + points).min(self.max);
        true
    }

    pub fn heal(&mut self, ally: Option<&mut Self>) -> bool {
        if self.heal_cd > 0. || self.downed.is_some() {
            return false;
        }
        let target = ally.unwrap_or(self);
        if !target.recover(target.max * 0.45) {
            return false;
        }
        self.heal_cd = 14.;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revive_then_share_healing() {
        let mut a = Vitality::new(140.);
        let mut b = Vitality::new(100.);
        a.hurt(145.);
        assert!(a.downed.is_some());
        assert!(!b.heal(Some(&mut a)));
        assert!(!a.rescue(true, 1.));
        assert!(a.rescue(true, 0.3));
        assert_eq!(a.hp, 14.);
        assert!(b.heal(Some(&mut a)));
        assert_eq!(a.hp, 77.);
        assert_eq!(a.heal_cd, 0.);
        b.hurt(50.);
        assert!(!b.heal(None));
        b.tick(14.);
        assert!(b.heal(None));
        assert_eq!(b.hp, 95.);
    }
}
