use bevy::{
    core_pipeline::prepass::{DeferredPrepass, DepthPrepass},
    pbr::{
        DefaultOpaqueRendererMethod, ScreenSpaceAmbientOcclusion,
        ScreenSpaceReflections,
    },
    prelude::*,
};

#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
enum GraphicsMode {
    Performance,
    #[default]
    Ultra,
}

#[derive(Component)]
struct MainCamera;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.52, 0.75, 0.94)))
        // Bevy's built-in SSR currently requires the deferred renderer.
        .insert_resource(DefaultOpaqueRendererMethod::deferred())
        .init_resource::<GraphicsMode>()
        .add_plugins(DefaultPlugins)
        .add_systems(Startup, setup_scene)
        .add_systems(Update, toggle_graphics_mode)
        .run();
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    graphics_mode: Res<GraphicsMode>,
) {
    let camera = commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(10.0, 11.0, 17.0)
            .looking_at(Vec3::new(5.0, 0.0, 5.0), Vec3::Y),
        Msaa::Off,
        DepthPrepass,
        DeferredPrepass,
        MainCamera,
    ));

    if *graphics_mode == GraphicsMode::Ultra {
        camera.insert((
            ScreenSpaceReflections::default(),
            ScreenSpaceAmbientOcclusion::default(),
        ));
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 12_000.0,
            shadow_maps_enabled: *graphics_mode == GraphicsMode::Ultra,
            ..default()
        },
        Transform::from_rotation(Quat::from_euler(
            EulerRot::XYZ,
            -0.95,
            -0.65,
            0.0,
        )),
    ));

    let grass = materials.add(StandardMaterial {
        base_color: Color::srgb(0.36, 0.62, 0.27),
        perceptual_roughness: 0.92,
        ..default()
    });
    let dirt = materials.add(StandardMaterial {
        base_color: Color::srgb(0.42, 0.29, 0.18),
        perceptual_roughness: 1.0,
        ..default()
    });
    let stone = materials.add(StandardMaterial {
        base_color: Color::srgb(0.43, 0.46, 0.48),
        perceptual_roughness: 0.86,
        ..default()
    });
    let water = materials.add(StandardMaterial {
        base_color: Color::srgba(0.12, 0.42, 0.68, 0.82),
        metallic: 0.18,
        perceptual_roughness: 0.12,
        alpha_mode: AlphaMode::Blend,
        ..default()
    });

    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let mut ground_blocks = Vec::new();

    for x in -8..=8 {
        for z in -8..=8 {
            let height = (((x as f32 * 0.28).sin() + (z as f32 * 0.22).cos()) * 1.4)
                .round() as i32;

            for y in -3..=height {
                let material = if y == height {
                    grass.clone()
                } else if y >= height - 2 {
                    dirt.clone()
                } else {
                    stone.clone()
                };

                ground_blocks.push((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(material),
                    Transform::from_xyz(x as f32, y as f32, z as f32),
                ));
            }
        }
    }

    for block in ground_blocks {
        commands.spawn(block);
    }

    // A small reflective water test patch for the Ultra preset.
    commands.spawn((
        Mesh3d(meshes.add(Plane3d::default().mesh().size(7.0, 7.0))),
        MeshMaterial3d(water),
        Transform::from_xyz(0.0, -0.15, 0.0),
    ));

    commands.spawn((
        Text::new("VOXELCRAFT  |  Press G to switch graphics mode"),
        Node {
            position_type: PositionType::Absolute,
            top: px(16),
            left: px(16),
            ..default()
        },
    ));
}

fn toggle_graphics_mode(
    keys: Res<ButtonInput<KeyCode>>,
    mut mode: ResMut<GraphicsMode>,
    mut commands: Commands,
    cameras: Query<Entity, With<MainCamera>>,
    mut lights: Query<&mut DirectionalLight>,
) {
    if !keys.just_pressed(KeyCode::KeyG) {
        return;
    }

    *mode = match *mode {
        GraphicsMode::Performance => GraphicsMode::Ultra,
        GraphicsMode::Ultra => GraphicsMode::Performance,
    };

    let ultra = *mode == GraphicsMode::Ultra;

    for camera in &cameras {
        if ultra {
            commands.entity(camera).insert((
                ScreenSpaceReflections::default(),
                ScreenSpaceAmbientOcclusion::default(),
            ));
        } else {
            commands.entity(camera).remove::<ScreenSpaceReflections>();
            commands.entity(camera).remove::<ScreenSpaceAmbientOcclusion>();
        }
    }

    for mut light in &mut lights {
        light.shadow_maps_enabled = ultra;
    }

    info!("Graphics mode: {:?}", *mode);
}
