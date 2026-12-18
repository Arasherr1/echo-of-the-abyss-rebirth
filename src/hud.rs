//! Compact UI with independent labels and a backed energy meter.
use bevy::prelude::*;
use crate::Run;
use echo_rebirth::simulation::Realm;
#[derive(Resource,Default)]
pub struct HudStatus { pub finished: bool, pub notice: &'static str, pub notice_left: f32 }
#[derive(Component)]
pub(crate) struct RealmLabel;
#[derive(Component)]
pub(crate) struct EnergyLabel;
#[derive(Component)]
pub(crate) struct EnergyFill;
#[derive(Component)]
pub(crate) struct Objective;
#[derive(Component)]
pub(crate) struct Notice;
#[derive(Component)]
pub(crate) struct Outcome;

pub fn build(c:&mut Commands) {
    let ivory=Color::srgb(0.91,0.87,0.77);
    let gold=Color::srgb(0.77,0.65,0.45);
    let dark=Color::srgba(0.035,0.047,0.071,0.95);
    c.spawn((Node{position_type:PositionType::Absolute,left:Val::Px(20.0),top:Val::Px(20.0),
        width:Val::Px(248.0),padding:UiRect::all(Val::Px(14.0)),flex_direction:FlexDirection::Column,row_gap:Val::Px(6.0),..default()},BackgroundColor(dark)))
      .with_children(|p| {
        p.spawn((Text::new("ECHO / REBIRTH"),TextFont{font_size:13.0,..default()},TextColor(gold)));
        p.spawn((RealmLabel,Text::new("LIVING REALM"),TextFont{font_size:22.0,..default()},TextColor(ivory)));
        p.spawn((EnergyLabel,Text::new("SOUL 100 / 100"),TextFont{font_size:14.0,..default()},TextColor(ivory)));
        p.spawn((Node{width:Val::Percent(100.0),height:Val::Px(6.0),..default()},BackgroundColor(Color::srgb(0.15,0.19,0.23))))
          .with_children(|p| {p.spawn((EnergyFill,Node{width:Val::Percent(100.0),height:Val::Percent(100.0),..default()},BackgroundColor(Color::srgb(0.47,0.87,0.80))));});
        p.spawn((Objective,Text::new("SEALS 0 / 2"),TextFont{font_size:15.0,..default()},TextColor(ivory)));
      });
    c.spawn((Node{position_type:PositionType::Absolute,bottom:Val::Px(20.0),left:Val::Px(20.0),padding:UiRect::all(Val::Px(10.0)),flex_direction:FlexDirection::Column,row_gap:Val::Px(4.0),..default()},BackgroundColor(dark)))
      .with_children(|p| {
        p.spawn((Text::new("WASD / ARROWS  Move    SPACE  Shift    R  Restart"),TextFont{font_size:14.0,..default()},TextColor(ivory)));
        p.spawn((Notice,Text::new("Find both seals in their own reality."),TextFont{font_size:14.0,..default()},TextColor(gold)));
      });
    c.spawn((Outcome,Node{position_type:PositionType::Absolute,left:Val::Percent(0.0),right:Val::Percent(0.0),top:Val::Percent(38.0),padding:UiRect::all(Val::Px(22.0)),justify_content:JustifyContent::Center,..default()},BackgroundColor(dark),Visibility::Hidden))
      .with_children(|p| {p.spawn((Text::new("THE GATE REMEMBERS\nJourney complete — press R to return"),TextFont{font_size:26.0,..default()},TextColor(ivory)));});
}
pub(crate) fn refresh(
    time:Res<Time>,run:Res<Run>,mut status:ResMut<HudStatus>,
    mut texts:Query<(&mut Text,&mut TextColor,Option<&RealmLabel>,Option<&EnergyLabel>,Option<&Objective>,Option<&Notice>)>,
    mut fill:Query<(&mut Node,&mut BackgroundColor),With<EnergyFill>>,
    mut outcome:Query<&mut Visibility,With<Outcome>>,
) {
    status.notice_left=(status.notice_left-time.delta_secs()).max(0.0);
    let living=run.0.realm==Realm::Living;
    let accent=if living {Color::srgb(0.47,0.87,0.80)} else {Color::srgb(0.74,0.48,0.94)};
    for (mut txt,mut color,realm,energy,objective,notice) in &mut texts {
        let next=if realm.is_some() {
            color.0=accent;
            if living {"LIVING / CIRCLE".to_owned()} else {"HOLLOW / DIAMOND".to_owned()}
        } else if energy.is_some() {format!("SOUL {:.0} / 100",run.0.energy)}
        else if objective.is_some() {format!("SEALS {} / 2\n{}",run.0.seals.iter().filter(|s|**s).count(),if run.0.gate_open() {"Enter the northern gate"} else {"Seek circle and diamond"})}
        else if notice.is_some() {if status.notice_left>0.0 {status.notice.to_owned()} else {"Find both seals in their own reality.".to_owned()}}
        else {continue};
        if txt.0!=next {txt.0=next;}
    }
    for (mut n,mut bg) in &mut fill {n.width=Val::Percent(run.0.energy.clamp(0.0,100.0));bg.0=accent;}
    for mut v in &mut outcome {*v=if status.finished {Visibility::Visible} else {Visibility::Hidden};}
}
