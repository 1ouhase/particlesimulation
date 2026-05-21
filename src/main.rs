use bevy::window::PrimaryWindow;
use bevy::{color, prelude::*};
use rand::Rng;
use rand::{SeedableRng, rngs::ChaCha8Rng};
use bevy::diagnostic::FrameTimeDiagnosticsPlugin;
use bevy::diagnostic::DiagnosticsStore;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(FrameTimeDiagnosticsPlugin::default())
        .add_systems(Startup, setup)
        .add_systems(Update, (spawn, update_sprite, fps, partic_count))
        .add_systems(Update, despawn)
        .run();
}

fn setup(mut commands: Commands) {
    commands.insert_resource(RandomSource(ChaCha8Rng::seed_from_u64(1234)));
    commands.spawn(Camera2d);

    commands.spawn((
        Text::new("fps: 0"),
        FPS,
        Node {
            position_type: PositionType::Absolute,
            left: px(10),
            top: px(10),
            ..default()
        }
    ));
    commands.spawn((
        Text::new("particles: 0"),
        Count,
        Node {
            position_type: PositionType::Absolute,
            left: px(10),
            top: px(35),
            ..default()
        }
    ));

}

#[derive(Component)]
struct Velocity(Vec2);

#[derive(Component)]
struct LifeTime(u32);

#[derive(Component)]
struct FPS;

#[derive(Component)]
struct Count;

#[derive(Resource)]
struct RandomSource(ChaCha8Rng);

fn spawn(
    mut commands: Commands,
    mouse: Res<ButtonInput<MouseButton>>,
    mut rand: ResMut<RandomSource>,
    window: Single<&Window, With<PrimaryWindow>>,
    cam: Query<(&Camera, &GlobalTransform)>,
    time: Res<Time>
) {
    if !mouse.pressed(MouseButton::Left) {
        return;
    }
    for _ in 0..1000 {
        let rand_col = (rand.0.next_u32() as f32) / 100000.0;
        let rand_x = (rand.0.next_u32() as f32) / 100000.0;
        let rand_y = (rand.0.next_u32() as f32) / 100000.0;
        let col = color::Color::hsv(rand_col % 360.0, 1.0, 1.0);
        let (camera, camera_transform) = cam.single().unwrap();

        if let Some(position) = window
            .cursor_position()
            .and_then(|cursor| camera.viewport_to_world(camera_transform, cursor).ok())
            .map(|ray| ray.origin.truncate())
        {
            commands.spawn((
                Transform::from_translation(Vec3::from((position, 0.0))),
                Velocity(Vec2::new((rand_x % 5.0) - 2.5, (rand_y % 5.0) - 2.5)),
                LifeTime(500),
                Sprite::from_color(col, Vec2::splat(5.0)),
            ));
        }
    }
}

fn update_sprite(partic: Query<(&mut Transform, &Velocity)>) {
    for (mut transform, velocity) in partic {
        transform.translation += Vec3::from((velocity.0, 0.0));
    }
}

fn despawn(mut commands: Commands, partic: Query<(&mut LifeTime, Entity)>, time: Res<Time>) {
    for (mut lifetime, e) in partic {
        lifetime.0 -= 1;
        if lifetime.0 <= 0 {
            commands.entity(e).despawn();
        }
    }
}

fn fps(mut fps: Single<&mut Text, With<FPS>>, diagnostics: Res<DiagnosticsStore>) {
    if let Some(value) = diagnostics
            .get(&FrameTimeDiagnosticsPlugin::FPS)
            .and_then(|fps| fps.average()) {
                fps.0 = format!("fps: {}", value as u16)
            }

    
}

fn partic_count(partic: Query<(), With<Sprite>>, mut count: Single<&mut Text, With<Count>>) {
    count.0 = format!("particles: {}", partic.count());
}