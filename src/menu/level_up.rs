use crate::gameplay::health::Health;
use crate::gameplay::player::weapon::WeaponSlots;
use crate::gameplay::player::{LevelUp, Player, Xp};
use crate::menu::{Menu, MenuAssets};
use crate::theme::widget;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;
use rand::prelude::IndexedRandom;
use widget::{button, header, ui_root};

pub fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Menu::LevelUp), spawn_level_up_menu);
    app.add_observer(open_menu);
}

#[derive(Clone, Copy)]
struct Upgrade {
    label: &'static str,
    function: fn(&mut WeaponSlots, &mut Health),
}

fn upgrades_availables() -> Vec<Upgrade> {
    vec![
        Upgrade {
            label: "Damages ++",
            function: damages_effect,
        },
        Upgrade {
            label: "Bullet Speed ++",
            function: increase_attack_speed,
        },
        Upgrade {
            label: "Fire Rate ++",
            function: increase_fire_rate,
        },
        Upgrade {
            label: "Health max ++",
            function: increase_health_max,
        },
    ]
}

fn damages_effect(weapon_slot: &mut WeaponSlots, _: &mut Health) {
    let Some(w) = weapon_slot.slots.get_mut(0) else {
        return;
    };
    w.inc_damage(0.1);
}

fn increase_attack_speed(weapon_slot: &mut WeaponSlots, _: &mut Health) {
    let Some(w) = weapon_slot.slots.get_mut(0) else {
        return;
    };
    w.inc_speed(0.1);
}

fn increase_fire_rate(weapon_slot: &mut WeaponSlots, _: &mut Health) {
    let Some(w) = weapon_slot.slots.get_mut(0) else {
        return;
    };
    w.inc_fire_rate(0.8);
}

fn increase_health_max(_: &mut WeaponSlots, health: &mut Health) {
    health.inc_max_health(0.10);
}

fn make_button(assets: &MenuAssets, upgrade: Upgrade) -> impl Bundle {
    button(
        assets,
        upgrade.label,
        move |_: On<Activate>,
              mut next: ResMut<NextState<Menu>>,
              mut xp: Single<&mut Xp>,
              mut weapon_slot: Single<&mut WeaponSlots>,
              mut health: Single<&mut Health, With<Player>>| {
            xp.level_up();
            (upgrade.function)(&mut weapon_slot, &mut health);
            next.set(Menu::None);
        },
    )
}

fn open_menu(_on: On<LevelUp>, mut next: ResMut<NextState<Menu>>) {
    next.set(Menu::LevelUp);
}

fn spawn_level_up_menu(mut commands: Commands, assets: Res<MenuAssets>, xp: Single<&Xp>) {
    let upgrades = upgrades_availables();
    let picks = upgrades.sample(&mut rand::rng(), 3);

    commands
        .spawn((
            ui_root("LevelUp Menu"),
            GlobalZIndex(2),
            DespawnOnExit(Menu::LevelUp),
        ))
        .with_children(|parent| {
            parent.spawn(header(&assets, format!("Level up {}", xp.level)));
            for &pick in picks {
                parent.spawn(make_button(&assets, pick));
            }
            parent.spawn(button(&assets, "Skip", skip_menu));
        });
}

fn skip_menu(_: On<Activate>, mut next: ResMut<NextState<Menu>>, mut xp: Single<&mut Xp>) {
    xp.skip();
    next.set(Menu::None);
}
