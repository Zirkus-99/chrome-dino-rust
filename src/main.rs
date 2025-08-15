use bevy::prelude::*;
use bevy::window::WindowResolution;
use bevy::sprite::MaterialMesh2dBundle;
use rand::Rng;

const WINDOW_WIDTH: f32 = 800.0;
const WINDOW_HEIGHT: f32 = 600.0;
const GROUND_HEIGHT: f32 = 100.0;
const DINO_SIZE: f32 = 40.0;
const OBSTACLE_WIDTH: f32 = 20.0;
const OBSTACLE_HEIGHT: f32 = 60.0;
const GRAVITY: f32 = -800.0;
const JUMP_FORCE: f32 = 400.0;
const GAME_SPEED: f32 = 200.0;

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Chrome Dino Game".into(),
                resolution: WindowResolution::new(WINDOW_WIDTH, WINDOW_HEIGHT),
                resizable: false,
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::rgb(0.9, 0.9, 0.9)))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                handle_input,
                update_dino,
                spawn_obstacles,
                update_obstacles,
                check_collisions,
                update_score,
                handle_game_over,
            ),
        )
        .run();
}

#[derive(Component)]
struct Dino {
    velocity: f32,
    on_ground: bool,
}

#[derive(Component)]
struct Obstacle;

#[derive(Component)]
struct Ground;

#[derive(Component)]
struct ScoreText;

#[derive(Resource)]
struct GameState {
    score: u32,
    is_game_over: bool,
    obstacle_timer: Timer,
}

impl Default for GameState {
    fn default() -> Self {
        Self {
            score: 0,
            is_game_over: false,
            obstacle_timer: Timer::from_seconds(2.0, TimerMode::Repeating),
        }
    }
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    commands.spawn(Camera2dBundle::default());

    commands.init_resource::<GameState>();

    // 创建地面
    commands.spawn((
        MaterialMesh2dBundle {
            mesh: meshes
                .add(shape::Quad::new(Vec2::new(WINDOW_WIDTH, GROUND_HEIGHT)).into())
                .into(),
            material: materials.add(ColorMaterial::from(Color::rgb(0.9, 0.85, 0.7))),
            transform: Transform::from_translation(Vec3::new(
                0.0,
                -WINDOW_HEIGHT / 2.0 + GROUND_HEIGHT / 2.0,
                0.0,
            )),
            ..default()
        },
        Ground,
    ));

    // 创建小恐龙
    commands.spawn((
        MaterialMesh2dBundle {
            mesh: meshes
                .add(shape::Quad::new(Vec2::new(DINO_SIZE, DINO_SIZE)).into())
                .into(),
            material: materials.add(ColorMaterial::from(Color::rgb(0.2, 0.8, 0.2))),
            transform: Transform::from_translation(Vec3::new(
                -WINDOW_WIDTH / 2.0 + 100.0,
                -WINDOW_HEIGHT / 2.0 + GROUND_HEIGHT + DINO_SIZE / 2.0,
                1.0,
            )),
            ..default()
        },
        Dino {
            velocity: 0.0,
            on_ground: true,
        },
    ));

    // 创建分数文本
    commands.spawn((
        TextBundle::from_section(
            "Score: 0",
            TextStyle {
                font_size: 30.0,
                color: Color::BLACK,
                ..default()
            },
        )
        .with_style(Style {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            right: Val::Px(10.0),
            ..default()
        }),
        ScoreText,
    ));
}

fn handle_input(
    keyboard_input: Res<Input<KeyCode>>,
    mut dino_query: Query<&mut Dino>,
    game_state: Res<GameState>,
) {
    if game_state.is_game_over {
        return;
    }

    if let Ok(mut dino) = dino_query.get_single_mut() {
        if keyboard_input.just_pressed(KeyCode::Space) && dino.on_ground {
            dino.velocity = JUMP_FORCE;
            dino.on_ground = false;
        }
    }
}

fn update_dino(
    mut dino_query: Query<(&mut Transform, &mut Dino)>,
    time: Res<Time>,
    game_state: Res<GameState>,
) {
    if game_state.is_game_over {
        return;
    }

    if let Ok((mut transform, mut dino)) = dino_query.get_single_mut() {
        // 应用重力
        dino.velocity += GRAVITY * time.delta_seconds();

        // 更新位置
        transform.translation.y += dino.velocity * time.delta_seconds();

        // 检查是否落地
        let ground_y = -WINDOW_HEIGHT / 2.0 + GROUND_HEIGHT + DINO_SIZE / 2.0;
        if transform.translation.y <= ground_y {
            transform.translation.y = ground_y;
            dino.velocity = 0.0;
            dino.on_ground = true;
        }
    }
}

fn spawn_obstacles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    mut game_state: ResMut<GameState>,
    time: Res<Time>,
) {
    if game_state.is_game_over {
        return;
    }

    game_state.obstacle_timer.tick(time.delta());

    if game_state.obstacle_timer.just_finished() {
        let mut rng = rand::thread_rng();
        let obstacle_height = rng.gen_range(40.0..80.0);

        commands.spawn((
            MaterialMesh2dBundle {
                mesh: meshes
                    .add(shape::Quad::new(Vec2::new(OBSTACLE_WIDTH, obstacle_height)).into())
                    .into(),
                material: materials.add(ColorMaterial::from(Color::rgb(0.4, 0.6, 0.2))),
                transform: Transform::from_translation(Vec3::new(
                    WINDOW_WIDTH / 2.0 + OBSTACLE_WIDTH,
                    -WINDOW_HEIGHT / 2.0 + GROUND_HEIGHT + obstacle_height / 2.0,
                    1.0,
                )),
                ..default()
            },
            Obstacle,
        ));

        // 随机化下一个障碍物的间隔
        let next_interval = rng.gen_range(1.5..3.0);
        game_state.obstacle_timer = Timer::from_seconds(next_interval, TimerMode::Repeating);
    }
}

fn update_obstacles(
    mut commands: Commands,
    mut obstacle_query: Query<(Entity, &mut Transform), With<Obstacle>>,
    time: Res<Time>,
    game_state: Res<GameState>,
) {
    if game_state.is_game_over {
        return;
    }

    for (entity, mut transform) in obstacle_query.iter_mut() {
        transform.translation.x -= GAME_SPEED * time.delta_seconds();

        // 删除超出屏幕的障碍物
        if transform.translation.x < -WINDOW_WIDTH / 2.0 - OBSTACLE_WIDTH {
            commands.entity(entity).despawn();
        }
    }
}

fn check_collisions(
    dino_query: Query<&Transform, (With<Dino>, Without<Obstacle>)>,
    obstacle_query: Query<&Transform, (With<Obstacle>, Without<Dino>)>,
    mut game_state: ResMut<GameState>,
) {
    if game_state.is_game_over {
        return;
    }

    if let Ok(dino_transform) = dino_query.get_single() {
        for obstacle_transform in obstacle_query.iter() {
            let dino_pos = dino_transform.translation;
            let obstacle_pos = obstacle_transform.translation;

            // 简单的AABB碰撞检测
            if (dino_pos.x - DINO_SIZE / 2.0 < obstacle_pos.x + OBSTACLE_WIDTH / 2.0)
                && (dino_pos.x + DINO_SIZE / 2.0 > obstacle_pos.x - OBSTACLE_WIDTH / 2.0)
                && (dino_pos.y - DINO_SIZE / 2.0 < obstacle_pos.y + OBSTACLE_HEIGHT / 2.0)
                && (dino_pos.y + DINO_SIZE / 2.0 > obstacle_pos.y - OBSTACLE_HEIGHT / 2.0)
            {
                game_state.is_game_over = true;
                break;
            }
        }
    }
}

fn update_score(
    mut game_state: ResMut<GameState>,
    mut score_query: Query<&mut Text, With<ScoreText>>,
    time: Res<Time>,
) {
    if game_state.is_game_over {
        return;
    }

    // 每秒增加10分
    game_state.score += (time.delta_seconds() * 10.0) as u32;

    if let Ok(mut text) = score_query.get_single_mut() {
        text.sections[0].value = format!("Score: {}", game_state.score);
    }
}

fn handle_game_over(
    mut commands: Commands,
    keyboard_input: Res<Input<KeyCode>>,
    mut game_state: ResMut<GameState>,
    obstacle_query: Query<Entity, With<Obstacle>>,
    mut dino_query: Query<(&mut Transform, &mut Dino)>,
) {
    if game_state.is_game_over {
        // 重新开始游戏
        if keyboard_input.just_pressed(KeyCode::R) {
            // 重置游戏状态
            game_state.score = 0;
            game_state.is_game_over = false;
            game_state.obstacle_timer = Timer::from_seconds(2.0, TimerMode::Repeating);

            // 删除所有障碍物
            for entity in obstacle_query.iter() {
                commands.entity(entity).despawn();
            }

            // 重置恐龙位置
            if let Ok((mut transform, mut dino)) = dino_query.get_single_mut() {
                transform.translation.y = -WINDOW_HEIGHT / 2.0 + GROUND_HEIGHT + DINO_SIZE / 2.0;
                dino.velocity = 0.0;
                dino.on_ground = true;
            }
        }
    }
}
