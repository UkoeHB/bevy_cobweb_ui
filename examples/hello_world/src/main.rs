/// Simplest possible scene.
///
/// We use a local cobfile here. The `main.cob` file is adjacent to `main.rs` in the file system and shares a name.

use bevy::prelude::*;
use bevy_cobweb_ui::prelude::*;

//-------------------------------------------------------------------------------------------------------------------

fn build_ui(mut c: Commands, mut s: SceneBuilder)
{
    c.spawn(Camera2d);
    c.ui_root()
        .spawn_scene_simple(local!("scene"), &mut s);
}

//-------------------------------------------------------------------------------------------------------------------

fn main()
{
    let mut app = App::new();
    app
        .add_plugins(bevy::DefaultPlugins)
        .add_plugins(CobwebUiPlugin)
        .add_systems(OnEnter(LoadState::Done), build_ui);
    load_local!(app, "main.cob");

    app.run();


    // For inspecting with egui
        //.add_plugins(bevy_egui::EguiPlugin { enable_multipass_for_primary_context: true })
        //.add_plugins(bevy_inspector_egui::quick::WorldInspectorPlugin::new())
        //.insert_resource(UiScale(6.0))
}

//-------------------------------------------------------------------------------------------------------------------
