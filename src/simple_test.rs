use bevy::prelude::*;

fn main() {
    println!("正在启动游戏窗口...");
    
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "测试窗口".into(),
                resolution: (400.0, 300.0).into(),
                ..default()
            }),
            ..default()
        }))
        .insert_resource(ClearColor(Color::rgb(0.2, 0.8, 0.2)))
        .add_systems(Startup, setup)
        .run();
}

fn setup(mut commands: Commands) {
    commands.spawn(Camera2dBundle::default());
    println!("游戏窗口已启动！");
}