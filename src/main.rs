mod menu;
mod palette;

use bevy::prelude::*;
use bevy::window::{MonitorSelection, WindowMode};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Afterlive".into(),
                mode: WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(palette::BLACK))
        .add_plugins(menu::MenuPlugin)
        .run();
}
