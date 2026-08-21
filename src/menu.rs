use bevy::color::Mix;
use bevy::prelude::*;
use bevy::text::LetterSpacing;
use bevy::window::PrimaryWindow;

const TEXT_IDLE: Color = Color::srgba(0.82, 0.80, 0.74, 0.82);
const TEXT_HOVER: Color = Color::srgb(0.98, 0.94, 0.86);
const ACCENT: Color = Color::srgb(0.86, 0.52, 0.22);
const HOVER_FILL: Color = Color::srgba(0.05, 0.04, 0.03, 0.35);
const TITLE: Color = Color::srgb(0.96, 0.94, 0.90);
const FONT_PATH: &str = "fonts/Manrope-VariableFont_wght.ttf";
const TITLE_TEXT: &str = "AFTERLIVE";
const TITLE_RULE_LETTERS: f32 = 3.0;

/// Primary UI grid step.
const GRID: f32 = 15.0;
/// Secondary UI grid step.
const GRID_FINE: f32 = 5.0;

pub struct MenuPlugin;

impl Plugin for MenuPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_menu).add_systems(
            Update,
            (
                cover_menu_background,
                match_title_rule_width,
                style_menu_buttons,
                activate_menu_buttons,
            ),
        );
    }
}

#[derive(Component)]
struct MenuBackground;

#[derive(Component)]
struct MenuTitle;

#[derive(Component)]
struct MenuTitleRule;

#[derive(Component)]
struct MenuButtonVisual {
    hover: f32,
}

#[derive(Component, Clone, Copy)]
enum MenuAction {
    NewGame,
    LoadGame,
    Settings,
    Quit,
}

fn manrope(font: Handle<Font>, size: f32, weight: FontWeight) -> TextFont {
    TextFont {
        font: FontSource::Handle(font),
        font_size: FontSize::Px(size),
        weight,
        ..default()
    }
}

fn spawn_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    let font = asset_server.load(FONT_PATH);

    commands.spawn(Camera2d);
    commands.spawn((
        Node {
            width: percent(100),
            height: percent(100),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        children![
            (
                ImageNode::new(asset_server.load("menu/background.webp"))
                    .with_mode(NodeImageMode::Stretch),
                MenuBackground,
                Node {
                    position_type: PositionType::Absolute,
                    ..default()
                },
            ),
            (
                Node {
                    width: percent(100),
                    height: percent(100),
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::FlexStart,
                    padding: UiRect::new(px(GRID * 4.0), px(0), px(0), px(0)),
                    ..default()
                },
                GlobalZIndex(1),
                BackgroundGradient::from(LinearGradient::to_right(vec![
                    ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.62), 0.0),
                    ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.28), 22.0),
                    ColorStop::percent(Color::srgba(0.0, 0.0, 0.0, 0.0), 48.0),
                ])),
                children![(
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::FlexStart,
                        row_gap: px(0),
                        ..default()
                    },
                    children![
                        (
                            Text::new(TITLE_TEXT),
                            MenuTitle,
                            manrope(font.clone(), GRID * 2.0, FontWeight::LIGHT),
                            TextColor(TITLE),
                            LetterSpacing::Px(GRID),
                            UiTransform::from_translation(Val2::px(0, GRID)),
                            Node {
                                margin: UiRect::new(px(GRID), px(0), px(0), px(0)),
                                ..default()
                            },
                        ),
                        (
                            MenuTitleRule,
                            Node {
                                height: px(1.0),
                                margin: UiRect::new(px(GRID), px(0), px(GRID * 3.0), px(GRID * 2.0)),
                                ..default()
                            },
                            BackgroundColor(ACCENT),
                        ),
                        (
                            Node {
                                flex_direction: FlexDirection::Column,
                                align_items: AlignItems::FlexStart,
                                row_gap: px(GRID),
                                ..default()
                            },
                            children![
                                menu_button("Новая игра", MenuAction::NewGame, font.clone()),
                                menu_button("Загрузить игру", MenuAction::LoadGame, font.clone()),
                                menu_button("Настройки", MenuAction::Settings, font.clone()),
                                menu_button("Выйти из игры", MenuAction::Quit, font),
                            ],
                        ),
                    ],
                )],
            ),
        ],
    ));
}

fn match_title_rule_width(
    title: Query<&ComputedNode, With<MenuTitle>>,
    mut rule: Query<(&ComputedNode, &mut Node), With<MenuTitleRule>>,
) {
    let Ok(title) = title.single() else {
        return;
    };
    if title.is_empty() {
        return;
    }

    let title_width = title.size().x * title.inverse_scale_factor();
    let letters = TITLE_TEXT.chars().count() as f32;
    let glyph = (title_width - (letters - 1.0) * GRID) / letters;
    let width = ((TITLE_RULE_LETTERS * glyph + (TITLE_RULE_LETTERS - 1.0) * GRID) / GRID_FINE)
        .round()
        * GRID_FINE;
    let Ok((computed, mut node)) = rule.single_mut() else {
        return;
    };
    let current = computed.size().x * computed.inverse_scale_factor();
    if (current - width).abs() < 0.5 {
        return;
    }
    node.width = px(width);
}

fn menu_button(label: &'static str, action: MenuAction, font: Handle<Font>) -> impl Bundle {
    (
        Button,
        action,
        MenuButtonVisual { hover: 0.0 },
        Node {
            min_width: px(GRID * 21.0),
            padding: UiRect::px(GRID_FINE * 2.0, GRID * 2.0, GRID, GRID),
            border: UiRect::left(px(GRID_FINE)),
            align_items: AlignItems::Center,
            ..default()
        },
        BorderColor::DEFAULT,
        BackgroundColor(Color::NONE),
        children![(
            Text::new(label),
            manrope(font, GRID_FINE * 4.0, FontWeight::MEDIUM),
            TextColor(TEXT_IDLE),
        )],
    )
}

fn style_menu_buttons(
    time: Res<Time>,
    mut buttons: Query<(
        &Interaction,
        &mut MenuButtonVisual,
        &mut BorderColor,
        &mut BackgroundColor,
        &Children,
    )>,
    mut texts: Query<&mut TextColor>,
) {
    let dt = time.delta_secs();
    let follow = 1.0 - (-14.0 * dt).exp();

    for (interaction, mut visual, mut border, mut background, children) in &mut buttons {
        let target = match *interaction {
            Interaction::None => 0.0,
            Interaction::Hovered | Interaction::Pressed => 1.0,
        };
        let previous = visual.hover;
        visual.hover = visual.hover.lerp(target, follow);
        if target == 0.0 && previous < 0.001 && visual.hover < 0.001 {
            visual.hover = 0.0;
            continue;
        }
        let t = visual.hover;
        let pressed = matches!(*interaction, Interaction::Pressed);

        *border = BorderColor {
            left: Color::NONE.mix(&ACCENT, t),
            ..BorderColor::DEFAULT
        };
        *background = BackgroundColor(Color::NONE.mix(&HOVER_FILL, t));

        let text = if pressed {
            ACCENT
        } else {
            TEXT_IDLE.mix(&TEXT_HOVER, t)
        };
        for child in children.iter() {
            if let Ok(mut color) = texts.get_mut(child) {
                color.0 = text;
            }
        }
    }
}

fn activate_menu_buttons(
    mut exit: MessageWriter<AppExit>,
    buttons: Query<(&Interaction, &MenuAction), (Changed<Interaction>, With<Button>)>,
) {
    for (interaction, action) in &buttons {
        if *interaction != Interaction::Pressed {
            continue;
        }
        match action {
            MenuAction::NewGame | MenuAction::LoadGame | MenuAction::Settings => {}
            MenuAction::Quit => {
                exit.write(AppExit::Success);
            }
        }
    }
}

fn cover_menu_background(
    windows: Query<&Window, With<PrimaryWindow>>,
    images: Res<Assets<Image>>,
    mut backgrounds: Query<(&ImageNode, &mut Node), With<MenuBackground>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let win = window.size();
    if win.x <= 0.0 || win.y <= 0.0 {
        return;
    }

    for (image_node, mut node) in &mut backgrounds {
        let Some(image) = images.get(&image_node.image) else {
            continue;
        };
        let img = image.size_f32();
        if img.x <= 0.0 || img.y <= 0.0 {
            continue;
        }
        let scale = (win.x / img.x).max(win.y / img.y);
        let size = img * scale;
        let width = px(size.x);
        let height = px(size.y);
        if node.width == width && node.height == height {
            continue;
        }
        node.width = width;
        node.height = height;
    }
}
