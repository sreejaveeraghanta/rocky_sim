use bevy::prelude::*;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Load the first scene in "assets/models/my_model.glb"
    let scene = asset_server.load(
        GltfAssetLabel::Scene(0).from_asset("Rocky.glb")

    );

    // Spawn the 3D model
    commands.spawn((
        WorldAssetRoot(scene),
        Transform::from_scale(Vec3::splat(0.03)),
    ));

    // Add a light and camera so the model is visible
    commands.spawn((
        DirectionalLight::default(),
        Transform::from_xyz(4.0, 3.0, 4.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 4.0, 5.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));
}
