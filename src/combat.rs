//! Engine-independent fantasy combat rules. All times are in game seconds.
use crate::simulation::Realm;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Action { Light, Heavy, Dash, Parry }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Impact { Dodged, Parried, Hurt }
#[derive(Debug, Clone)]
pub struct Fighter {
    pub stamina: f32,
    pub combo: u8,
    pub dash: f32,
    pub parry: f32,
    pub recovery: f32,
    pub effect: f32,
    pub invulnerable: f32,
    combo_left: f32,
}
impl Default for Fighter {
    fn default() -> Self {
        Self { stamina:100.,combo:0,dash:0.,parry:0.,recovery:0.,effect:0.,invulnerable:0.,combo_left:0. }
    }
}
impl Fighter {
    pub fn tick(&mut self, dt:f32) {
        let dt=dt.max(0.);
        self.stamina=(self.stamina+22.*dt).min(100.);
        for timer in [&mut self.dash,&mut self.parry,&mut self.recovery,&mut self.effect,&mut self.invulnerable,&mut self.combo_left] {
            *timer=(*timer-dt).max(0.);
        }
        if self.combo_left==0. {self.combo=0;}
    }
    pub fn begin(&mut self, action:Action) -> Option<f32> {
        if self.recovery>0. || self.dash>0. {return None;}
        let (cost,recovery)=match action {
            Action::Light=>(8.,0.29), Action::Heavy=>(22.,0.7),
            Action::Dash=>(20.,0.38), Action::Parry=>(12.,0.52),
        };
        if self.stamina<cost {return None;}
        self.stamina-=cost;
        self.recovery=recovery;
        match action {
            Action::Light=>{
                self.combo=self.combo%3+1; self.combo_left=0.85; self.effect=0.17;
                Some(if self.combo==3 {32.} else {20.})
            }
            Action::Heavy=>{self.combo=0;self.effect=0.25;Some(42.)}
            Action::Dash=>{self.dash=0.18;self.invulnerable=0.22;Some(0.)}
            Action::Parry=>{self.parry=0.19;Some(0.)}
        }
    }
    pub fn receive(&mut self, health:&mut f32, damage:f32)->Impact {
        if self.invulnerable>0. {return Impact::Dodged;}
        if self.parry>0. {
            self.parry=0.;self.stamina=(self.stamina+16.).min(100.);return Impact::Parried;
        }
        *health=(*health-damage.max(0.)).max(0.);
        self.invulnerable=0.55;
        Impact::Hurt
    }
}
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum Kind { Sentinel, Wraith }
#[derive(Clone,Copy,Debug,PartialEq)]
pub enum Phase { Approach, Tell(f32), Recover(f32) }
#[derive(Clone,Debug)]
pub struct Foe {
    pub realm:Realm, pub kind:Kind, pub hp:f32, pub phase:Phase,
}
impl Foe {
    pub fn new(realm:Realm,kind:Kind)->Self {
        Self {realm,kind,hp:if kind==Kind::Sentinel {85.}else{52.},phase:Phase::Approach}
    }
    pub fn alive(&self)->bool {self.hp>0.}
    pub fn speed(&self)->f32 {if self.kind==Kind::Sentinel {1.65}else{2.55}}
    pub fn hit(&mut self, damage:f32, heavy:bool) {
        let guarded=self.kind==Kind::Sentinel && matches!(self.phase,Phase::Approach) && !heavy;
        self.hp=(self.hp-damage.max(0.)*if guarded{0.5}else{1.}).max(0.);
    }
    /// Returns an impact event only on completion of a telegraphed move.
    pub fn advance(&mut self, dt:f32, active:bool, nearby:bool)->bool {
        if !active || !self.alive() {self.phase=Phase::Approach;return false;}
        let dt=dt.max(0.);
        self.phase=match self.phase {
            Phase::Approach if nearby=>Phase::Tell(if self.kind==Kind::Sentinel{0.78}else{0.52}),
            Phase::Tell(t) if t<=dt=>{self.phase=Phase::Recover(0.9);return nearby;},
            Phase::Tell(t)=>Phase::Tell(t-dt),
            Phase::Recover(t) if t<=dt=>Phase::Approach,
            Phase::Recover(t)=>Phase::Recover(t-dt),
            other=>other,
        };
        false
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn third_combo_is_stronger() {
        let mut f=Fighter::default();
        assert_eq!(f.begin(Action::Light),Some(20.));f.tick(0.3);
        assert_eq!(f.begin(Action::Light),Some(20.));f.tick(0.3);
        assert_eq!(f.begin(Action::Light),Some(32.));f.tick(1.);
        assert_eq!(f.combo,0);
    }
    #[test] fn cooldown_and_stamina_gate_actions() {
        let mut f=Fighter::default();
        assert!(f.begin(Action::Heavy).is_some());assert!(f.begin(Action::Light).is_none());
        f.tick(1.);f.stamina=1.;assert!(f.begin(Action::Dash).is_none());
        assert_eq!(f.stamina,1.);
    }
    #[test] fn dodge_and_parry_prevent_damage() {
        let mut f=Fighter::default();let mut hp=100.;
        f.begin(Action::Dash);assert_eq!(f.receive(&mut hp,15.),Impact::Dodged);
        f.tick(0.5);f.begin(Action::Parry);assert_eq!(f.receive(&mut hp,15.),Impact::Parried);
        assert_eq!(hp,100.);assert_eq!(f.receive(&mut hp,15.),Impact::Hurt);assert_eq!(hp,85.);
    }
    #[test] fn repeated_damage_is_gated_and_bounded() {
        let mut f=Fighter::default();let mut hp=10.;
        assert_eq!(f.receive(&mut hp,20.),Impact::Hurt);assert_eq!(hp,0.);
        assert_eq!(f.receive(&mut hp,20.),Impact::Dodged);
    }
    #[test] fn sentinel_guard_and_heavy() {
        let mut foe=Foe::new(Realm::Living,Kind::Sentinel);
        foe.hit(20.,false);assert_eq!(foe.hp,75.);
        foe.hit(42.,true);assert_eq!(foe.hp,33.);
    }
    #[test] fn telegraph_precedes_impact_and_recovery() {
        let mut foe=Foe::new(Realm::Hollow,Kind::Wraith);
        assert!(!foe.advance(0.1,true,true));assert!(matches!(foe.phase,Phase::Tell(_)));
        assert!(foe.advance(0.6,true,true));assert!(matches!(foe.phase,Phase::Recover(_)));
        assert!(!foe.advance(0.1,true,true));
    }
    #[test] fn inactive_foe_cancels_telegraph() {
        let mut foe=Foe::new(Realm::Hollow,Kind::Wraith);
        foe.advance(0.1,true,true);assert!(!foe.advance(1.,false,true));
        assert_eq!(foe.phase,Phase::Approach);
    }
    #[test] fn leaving_range_avoids_impact() {
        let mut foe=Foe::new(Realm::Living,Kind::Sentinel);
        foe.advance(0.1,true,true);assert!(!foe.advance(1.,true,false));
        assert!(matches!(foe.phase,Phase::Recover(_)));
    }
}
