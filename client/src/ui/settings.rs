//! The settings, in a dialog over the first screen or a race, in tabs since v1.0.0-rc.81: CONTROLS,
//! which key and which gamepad button does what; DRIVING, how the car answers and whether anything
//! vibrates; GRAPHICS and SOUND (`sound_graphics.rs`); and SERVER, on the first screen. On a
//! touchscreen, where there are no keys, CONTROLS holds what thumbs care about instead: which side
//! the steering is on, how large the controls are, and how far the thumb rolls for full lock.
//!
//! A binding is changed by picking it and pressing the key or the button it should be: the dialog
//! listens for the next one, and the menus stop answering meanwhile, so the arrows, Space and the
//! gamepad's own A can all be bound. Escape, or Start on a gamepad, gives up; Backspace or Delete
//! leaves the place empty. A key does one thing, so binding it takes it from whatever it did.
//! Everything is written out as it changes (see [`crate::preferences`]) and is in force from the
//! next lobby entered.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::text::EditableText;
use bevy::ui_widgets::Activate;

use super::navigation::MenuInput;
use super::theme::{self, Fonts};
use super::touch::{TouchOptions, Touchscreen};
use super::widgets::{
    ButtonKind, ButtonLabel, button, hint, hint_row, panel, set_text, text_field,
};
use crate::bindings::{Action, Bindable, Bindings, Input};
use crate::i18n::{tr, trf};
use crate::lobby::Ladder;
use crate::net::{Connection, Network};
use crate::preferences::{Preferences, StoredPreferences};
use crate::screen::Screen;
use crate::settings::{Script, default_host, server_url};

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsDialog>()
            .init_resource::<Listening>()
            .add_systems(OnEnter(Screen::Login), open_scripted)
            .add_systems(OnEnter(Screen::Lobby), open_scripted)
            .add_systems(OnExit(Screen::Login), close)
            .add_systems(OnExit(Screen::Lobby), close)
            .add_systems(
                Update,
                (
                    listen,
                    close_on_back,
                    change_tab,
                    show,
                    fill_tab,
                    style_tabs,
                    refresh,
                    super::sound_graphics::refresh,
                )
                    .chain()
                    // Over a race too, from its menu, since v0.1.21 (the user's word on 2026-11-23:
                    // "On doit pouvoir accéder aux settings en race aussi").
                    .run_if(in_state(Screen::Login).or_else(in_state(Screen::Lobby))),
            );
    }
}

/// Whether the dialog is up, and the tab it is on, the one it was left on when it opens again.
#[derive(Resource, Default)]
pub struct SettingsDialog {
    pub open: bool,
    tab: Tab,
    /// The server as typed, once its tab was left: taken up when the dialog closes.
    typed: Option<String>,
}

/// The tabs, left to right (since v1.0.0-rc.81, the user's word: "Fais des onglets pour réglages").
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
enum Tab {
    /// The keys and the buttons; on a phone, where the thumbs go.
    #[default]
    Controls,
    /// How the car answers them.
    Driving,
    Graphics,
    Sound,
    Server,
}

impl Tab {
    const ALL: [Tab; 5] = [
        Tab::Controls,
        Tab::Driving,
        Tab::Graphics,
        Tab::Sound,
        Tab::Server,
    ];

    fn label(self) -> &'static str {
        match self {
            Tab::Controls => "CONTROLS",
            Tab::Driving => "DRIVING",
            Tab::Graphics => "GRAPHICS",
            Tab::Sound => "SOUND",
            Tab::Server => "SERVER",
        }
    }

    /// The tabs there are here. The server is not offered on a phone, whose page already came from
    /// its server, nor over a race, which changing it would end, nor to a player alone, who has none.
    fn offered(touchscreen: Touchscreen, screen: Screen) -> impl Iterator<Item = Tab> {
        Self::ALL.into_iter().filter(move |tab| {
            *tab != Tab::Server
                || !cfg!(feature = "solo") && !touchscreen.0 && screen == Screen::Login
        })
    }

    /// The tab `step` further among those offered, wrapping round.
    fn stepped(self, step: isize, touchscreen: Touchscreen, screen: Screen) -> Tab {
        let tabs: Vec<Tab> = Self::offered(touchscreen, screen).collect();
        let at = tabs.iter().position(|tab| *tab == self).unwrap_or(0) as isize;
        tabs[(at + step).rem_euclid(tabs.len() as isize) as usize]
    }

    /// Puts back what the tab holds as it first was. The server's is its field.
    fn reset(self, preferences: &mut Preferences) {
        let first = Preferences::default();
        match self {
            Tab::Controls => {
                let (roll, pitch) = (
                    preferences.controls.invert_roll,
                    preferences.controls.invert_pitch,
                );
                preferences.controls = Bindings::default();
                preferences.controls.invert_roll = roll;
                preferences.controls.invert_pitch = pitch;
                preferences.touch = TouchOptions::default();
            }
            Tab::Driving => {
                preferences.controls.invert_roll = first.controls.invert_roll;
                preferences.controls.invert_pitch = first.controls.invert_pitch;
                preferences.vibration = first.vibration;
            }
            Tab::Graphics => {
                preferences.graphics = first.graphics;
                preferences.video = first.video;
                preferences.display = first.display;
            }
            Tab::Sound => preferences.audio = first.audio,
            Tab::Server => {}
        }
    }
}

#[derive(Component)]
struct TabButton(Tab);

/// Where the open tab is laid out, and which one is there.
#[derive(Component)]
struct TabBody(Option<Tab>);

/// The binding waiting for the next key or button, if one is. While it waits, the menus do not
/// answer (see `navigation.rs`): what is pressed is the answer.
#[derive(Resource, Default)]
pub struct Listening {
    current: Option<Listen>,
    /// A binding was settled on this frame: the press that settled it is not also "back".
    just_ended: bool,
}

struct Listen {
    action: Action,
    input: Input,
    /// The button that was picked, to give the focus back to.
    button: Entity,
    /// Not on the frame it starts: the press that picked the binding is still down.
    armed: bool,
}

impl Listening {
    pub fn active(&self) -> bool {
        self.current.is_some()
    }
}

#[derive(Component)]
struct SettingsRoot;

/// A place in the table of bindings.
#[derive(Component, Clone, Copy)]
struct BindButton {
    action: Action,
    input: Input,
}

/// A choice changed by pressing it: it moves on to its next value.
#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Vibration,
    Roll,
    Pitch,
    Side,
    Size,
    Steering,
}

impl Choice {
    fn label(self) -> &'static str {
        match self {
            Self::Vibration => "Vibration",
            Self::Roll => "Air Roll, left and right",
            Self::Pitch => "Air Roll, up and down",
            Self::Side => "Steering thumb",
            Self::Size => "Size of the controls",
            Self::Steering => "Steering",
        }
    }

    fn help(self) -> &'static str {
        match self {
            Self::Vibration => "On hits, drifts and boosts.",
            Self::Roll => "Inverted, it rolls against the stick.",
            Self::Pitch => "Inverted, forward lifts the nose.",
            Self::Side => "The other thumb accelerates.",
            Self::Size => "How far the thumbs travel.",
            Self::Steering => "How far the thumb rolls for full lock.",
        }
    }

    fn value(self, preferences: &Preferences) -> &'static str {
        let inverted = |on: bool| if on { "INVERTED" } else { "NORMAL" };
        match self {
            Self::Vibration if preferences.vibration => "ON",
            Self::Vibration => "OFF",
            Self::Roll => inverted(preferences.controls.invert_roll),
            Self::Pitch => inverted(preferences.controls.invert_pitch),
            Self::Side if preferences.touch.swapped => "RIGHT",
            Self::Side => "LEFT",
            Self::Size => preferences.touch.size.label(),
            Self::Steering => preferences.touch.steering.label(),
        }
    }

    fn step(self, preferences: &mut Preferences) {
        match self {
            Self::Vibration => preferences.vibration = !preferences.vibration,
            Self::Roll => preferences.controls.invert_roll = !preferences.controls.invert_roll,
            Self::Pitch => preferences.controls.invert_pitch = !preferences.controls.invert_pitch,
            Self::Side => preferences.touch.swapped = !preferences.touch.swapped,
            Self::Size => preferences.touch.size = preferences.touch.size.next(),
            Self::Steering => preferences.touch.steering = preferences.touch.steering.next(),
        }
    }
}

/// Where the player types the server to play on.
#[derive(Component)]
struct HostField;

/// What the game makes of what is typed there.
#[derive(Component)]
struct HostHelp;

/// A server has at most this many characters: a host and a path, not an essay.
const MAX_HOST_CHARS: usize = 80;

/// The line under the table that says what to do next.
#[derive(Component)]
struct Help;

/// `--settings` opens the dialog at once, for unattended looks at it: on the first screen, or over
/// the race when the run is headed into a lobby (since v0.1.21).
fn open_scripted(
    mut script: ResMut<Script>,
    mut dialog: ResMut<SettingsDialog>,
    screen: Res<State<Screen>>,
) {
    let to_a_lobby =
        script.lobby.is_some() || script.quick_play || script.ranked || script.watch.is_some();
    if to_a_lobby && *screen.get() == Screen::Login {
        return;
    }
    if std::mem::take(&mut script.settings) {
        dialog.open = true;
    }
    if std::mem::take(&mut script.sound_graphics) {
        dialog.tab = Tab::Graphics;
    }
    if let Some(wanted) = script.settings_tab.take()
        && let Some(tab) = Tab::ALL
            .into_iter()
            .find(|tab| tab.label().eq_ignore_ascii_case(&wanted))
    {
        dialog.tab = tab;
    }
}

fn close(mut dialog: ResMut<SettingsDialog>, mut listening: ResMut<Listening>) {
    dialog.open = false;
    *listening = Listening::default();
}

fn close_on_back(input: MenuInput, mut dialog: ResMut<SettingsDialog>, listening: Res<Listening>) {
    if dialog.open && !listening.active() && !listening.just_ended && input.back() {
        dialog.open = false;
    }
}

fn close_button(
    _: On<Activate>,
    mut dialog: ResMut<SettingsDialog>,
    mut listening: ResMut<Listening>,
) {
    dialog.open = false;
    *listening = Listening::default();
}

fn reset(
    _: On<Activate>,
    dialog: Res<SettingsDialog>,
    mut preferences: ResMut<StoredPreferences>,
    mut listening: ResMut<Listening>,
    mut hosts: Query<&mut EditableText, With<HostField>>,
) {
    *listening = Listening::default();
    // Taken up when the dialog closes, as anything typed there is.
    for mut host in &mut hosts {
        set_text(&mut host, &default_host());
    }
    preferences.update(|preferences| dialog.tab.reset(preferences));
}

fn start_listening(
    activate: On<Activate>,
    buttons: Query<&BindButton>,
    mut listening: ResMut<Listening>,
    mut focus: ResMut<InputFocus>,
) {
    let Ok(button) = buttons.get(activate.entity) else {
        return;
    };
    listening.current = Some(Listen {
        action: button.action,
        input: button.input,
        button: activate.entity,
        armed: false,
    });
    // Nothing has the focus while the dialog listens: a focused button would take Enter and
    // Space for itself, and Space is there to be bound.
    focus.clear();
}

fn step_choice(
    activate: On<Activate>,
    choices: Query<&Choice>,
    mut preferences: ResMut<StoredPreferences>,
) {
    if let Ok(choice) = choices.get(activate.entity) {
        preferences.update(|preferences| choice.step(preferences));
    }
}

/// What the next press means to a binding that is listening.
#[derive(Debug, PartialEq)]
enum Heard {
    Key(KeyCode),
    Button(GamepadButton),
    Unbind,
    GiveUp,
}

/// What these presses say to a binding listening for `input`: a key for a key, a button for a
/// button, and what gives up or unbinds from either device. Anything else is not heard at all,
/// and the dialog goes on listening.
fn hear(
    input: Input,
    keys: impl Iterator<Item = KeyCode>,
    buttons: impl Iterator<Item = GamepadButton>,
) -> Option<Heard> {
    for key in keys {
        match key {
            KeyCode::Escape => return Some(Heard::GiveUp),
            KeyCode::Backspace | KeyCode::Delete => return Some(Heard::Unbind),
            key if input != Input::Gamepad && key.bindable() => return Some(Heard::Key(key)),
            _ => {}
        }
    }
    for button in buttons {
        match button {
            GamepadButton::Start => return Some(Heard::GiveUp),
            button if input == Input::Gamepad && button.bindable() => {
                return Some(Heard::Button(button));
            }
            _ => {}
        }
    }
    None
}

/// Takes the next key or button for the binding that is waiting for one.
fn listen(
    mut listening: ResMut<Listening>,
    keyboard: Res<ButtonInput<KeyCode>>,
    gamepads: Query<&Gamepad>,
    mut preferences: ResMut<StoredPreferences>,
    mut focus: ResMut<InputFocus>,
) {
    listening.just_ended = false;
    let Some(listen) = &mut listening.current else {
        return;
    };
    if !listen.armed {
        listen.armed = true;
        return;
    }
    let heard = hear(
        listen.input,
        keyboard.get_just_pressed().copied(),
        gamepads
            .iter()
            .flat_map(|gamepad| gamepad.get_just_pressed().copied()),
    );
    let Some(heard) = heard else {
        return;
    };
    let (action, input, button) = (listen.action, listen.input, listen.button);
    match heard {
        Heard::Key(key) => preferences.update(|preferences| {
            preferences
                .controls
                .bind_key(action, input == Input::Alternate, key);
        }),
        Heard::Button(pressed) => {
            preferences.update(|preferences| preferences.controls.bind_button(action, pressed));
        }
        Heard::Unbind => {
            preferences.update(|preferences| preferences.controls.clear(action, input))
        }
        Heard::GiveUp => {}
    }
    listening.current = None;
    listening.just_ended = true;
    focus.set(button, FocusCause::Navigated);
}

/// Draws the dialog when it opens, and takes it down when it closes. What its tabs hold is
/// [`fill_tab`]'s.
fn show(
    mut commands: Commands,
    mut dialog: ResMut<SettingsDialog>,
    fonts: Res<Fonts>,
    touchscreen: Res<Touchscreen>,
    roots: Query<Entity, With<SettingsRoot>>,
    hosts: Query<&EditableText, With<HostField>>,
    mut server: ServerChange,
    mut focus: ResMut<InputFocus>,
    mut opener: Local<Option<Entity>>,
    screen: Res<State<Screen>>,
) {
    match (dialog.open, roots.single()) {
        (true, Err(_)) => {
            *opener = focus.get();
            dialog.typed = None;
            if !Tab::offered(*touchscreen, *screen.get()).any(|tab| tab == dialog.tab) {
                dialog.tab = Tab::Controls;
            }
            spawn_dialog(&mut commands, &fonts, *touchscreen, *screen.get());
        }
        (false, Ok(root)) => {
            // Still in its field, or kept from when its tab was left.
            let typed = hosts.single().map(|host| host.value().to_string()).ok();
            if let Some(typed) = typed.or(dialog.typed.take()) {
                server.play_on(&typed);
            }
            commands.entity(root).despawn();
            // Back to the button that opened it, so a gamepad carries on from there.
            match opener.take() {
                Some(opener) if commands.get_entity(opener).is_ok() => {
                    focus.set(opener, FocusCause::Navigated);
                }
                _ => focus.clear(),
            }
        }
        _ => {}
    }
}

/// Spawns the dialog, its tab still empty.
fn spawn_dialog(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    // The first screen, or a lobby since v0.1.21 (the settings over a race).
    screen: Screen,
) {
    let pick = |desk: f32, phone: f32| touchscreen.pick(desk, phone);
    let card = commands
        .spawn((
            Node {
                width: px(pick(1220.0, 720.0)),
                flex_direction: FlexDirection::Column,
                padding: px(pick(24.0, 12.0)).all(),
                row_gap: px(pick(16.0, 8.0)),
                border: px(1).all(),
                border_radius: BorderRadius::all(px(theme::RADIUS)),
                ..default()
            },
            panel(),
        ))
        // Nearly opaque: the first screen behind it is busy, and a table is read, not glanced at.
        .insert(BackgroundColor(Color::srgba(0.015, 0.03, 0.06, 0.97)))
        .with_children(|card| {
            // The title, and the tabs on its line: a phone has no height to spare.
            card.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                ..default()
            })
            .with_children(|header| {
                header.spawn((
                    Text::new(tr("SETTINGS")),
                    fonts.display(pick(36.0, 24.0)),
                    TextColor(theme::TEXT),
                    TextShadow {
                        offset: Vec2::new(3.0, 3.0),
                        color: theme::NEON.with_alpha(0.7),
                    },
                ));
                header
                    .spawn(Node {
                        column_gap: px(pick(8.0, 5.0)),
                        ..default()
                    })
                    .with_children(|tabs| {
                        for tab in Tab::offered(touchscreen, screen) {
                            tabs.spawn((
                                TabButton(tab),
                                button(fonts, ButtonKind::Quiet, tab.label()),
                            ))
                            .insert(Node {
                                height: px(pick(38.0, 42.0)),
                                padding: UiRect::horizontal(px(pick(20.0, 12.0))),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                border: px(1.5).all(),
                                border_radius: BorderRadius::all(px(theme::RADIUS_SMALL)),
                                ..default()
                            })
                            .observe(activate_tab);
                        }
                    });
            });
            // As tall whatever the tab, so the card stays where it is from one to the next.
            card.spawn((
                TabBody(None),
                Node {
                    flex_direction: FlexDirection::Column,
                    min_height: px(pick(TAB_HEIGHT.0, TAB_HEIGHT.1)),
                    row_gap: px(pick(6.0, 8.0)),
                    ..default()
                },
            ));
            card.spawn(Node {
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            })
            .with_children(|buttons| {
                buttons
                    .spawn(button(fonts, ButtonKind::Quiet, "RESET THIS TAB"))
                    .observe(reset);
                buttons
                    .spawn(button(fonts, ButtonKind::Primary, "CLOSE"))
                    .observe(close_button);
            });
        })
        .id();

    commands
        .spawn((
            SettingsRoot,
            DespawnOnExit(screen),
            super::navigation::Modal,
            GlobalZIndex(10),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                row_gap: px(18),
                ..default()
            },
            BackgroundColor(theme::BACKDROP),
        ))
        .add_child(card)
        .with_children(|root| {
            root.spawn((
                hint_row(),
                children![
                    hint(fonts, "Q E", "LB RB", "Tab"),
                    hint(fonts, "Enter", "A", "Change"),
                    hint(fonts, "Backspace", "Start", "Unbind / cancel"),
                    hint(fonts, "Esc", "B", "Close"),
                ],
            ));
        });
}

/// The shoulders, or Q and E, step through the tabs, wrapping round: not while a binding listens,
/// nor while a server is being typed.
fn change_tab(
    input: MenuInput,
    mut dialog: ResMut<SettingsDialog>,
    listening: Res<Listening>,
    touchscreen: Res<Touchscreen>,
    screen: Res<State<Screen>>,
    focus: Res<InputFocus>,
    fields: Query<(), With<EditableText>>,
) {
    if !dialog.open || listening.active() || listening.just_ended {
        return;
    }
    let typing = focus.get().is_some_and(|entity| fields.contains(entity));
    let key = |key| !typing && input.key(key);
    let left = key(KeyCode::KeyQ)
        || input.gamepad(GamepadButton::LeftTrigger)
        || input.gamepad(GamepadButton::LeftTrigger2);
    let right = key(KeyCode::KeyE)
        || input.gamepad(GamepadButton::RightTrigger)
        || input.gamepad(GamepadButton::RightTrigger2);
    let step = match (left, right) {
        (true, false) => -1,
        (false, true) => 1,
        _ => return,
    };
    dialog.tab = dialog.tab.stepped(step, *touchscreen, *screen.get());
}

fn activate_tab(
    activate: On<Activate>,
    buttons: Query<&TabButton>,
    mut dialog: ResMut<SettingsDialog>,
    mut listening: ResMut<Listening>,
) {
    if let Ok(button) = buttons.get(activate.entity) {
        *listening = Listening::default();
        dialog.tab = button.0;
    }
}

/// The open tab's button stands out from the others.
fn style_tabs(dialog: Res<SettingsDialog>, mut buttons: Query<(&TabButton, &mut ButtonKind)>) {
    for (button, mut kind) in &mut buttons {
        kind.set_if_neq(if button.0 == dialog.tab {
            ButtonKind::Secondary
        } else {
            ButtonKind::Quiet
        });
    }
}

/// Lays out the open tab, whenever it is not the one the dialog shows, and gives it the focus.
fn fill_tab(
    mut commands: Commands,
    mut dialog: ResMut<SettingsDialog>,
    fonts: Res<Fonts>,
    touchscreen: Res<Touchscreen>,
    preferences: Res<StoredPreferences>,
    mut bodies: Query<(Entity, &mut TabBody)>,
    hosts: Query<&EditableText, With<HostField>>,
    mut focus: ResMut<InputFocus>,
) {
    let Ok((body, mut shown)) = bodies.single_mut() else {
        return;
    };
    if !dialog.open || shown.0 == Some(dialog.tab) {
        return;
    }
    // What was typed outlives its field: it is taken up when the dialog closes.
    if let Ok(host) = hosts.single() {
        dialog.typed = Some(host.value().to_string());
    }
    shown.0 = Some(dialog.tab);
    commands.entity(body).despawn_related::<Children>();
    let (commands, touchscreen) = (&mut commands, *touchscreen);
    let first = match dialog.tab {
        Tab::Controls if touchscreen.0 => spawn_choices(
            commands,
            &fonts,
            touchscreen,
            body,
            &[Choice::Side, Choice::Size, Choice::Steering],
        ),
        Tab::Controls => spawn_bindings(commands, &fonts, body),
        Tab::Driving => spawn_choices(
            commands,
            &fonts,
            touchscreen,
            body,
            &[Choice::Roll, Choice::Pitch, Choice::Vibration],
        ),
        Tab::Graphics => super::sound_graphics::spawn_graphics(commands, &fonts, touchscreen, body),
        Tab::Sound => super::sound_graphics::spawn_sound(commands, &fonts, touchscreen, body),
        Tab::Server => {
            let host = dialog
                .typed
                .clone()
                .or_else(|| preferences.get().host.clone())
                .unwrap_or_else(default_host);
            spawn_server(commands, &fonts, touchscreen, body, &host)
        }
    };
    focus.set(first, FocusCause::Navigated);
}

/// The list a tab's rows go in: as wide as they read well.
pub(super) fn column(commands: &mut Commands, touchscreen: Touchscreen, body: Entity) -> Entity {
    let list = commands
        .spawn(Node {
            width: touchscreen.pick(px(760), percent(100)),
            align_self: AlignSelf::Center,
            flex_direction: FlexDirection::Column,
            row_gap: px(touchscreen.pick(18.0, 12.0)),
            margin: UiRect::top(px(touchscreen.pick(12.0, 2.0))),
            ..default()
        })
        .id();
    commands.entity(body).add_child(list);
    list
}

/// A row of a tab: what it sets, a line of help under it, and what sets it on the right.
pub(super) fn row(
    commands: &mut Commands,
    fonts: &Fonts,
    (label, color): (&str, Color),
    help: &str,
    controls: &[Entity],
) -> Entity {
    commands
        .spawn(Node {
            column_gap: px(12),
            align_items: AlignItems::Center,
            ..default()
        })
        .with_child((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            },
            children![
                (
                    Text::new(tr(label)),
                    fonts.text(16.5, 600),
                    TextColor(color),
                ),
                (
                    Text::new(tr(help)),
                    fonts.text(13.0, 400),
                    TextColor(theme::TEXT_FAINT),
                ),
            ],
        ))
        .add_children(controls)
        .id()
}

/// A button showing a value, which a press changes. `marker` says which to [`refresh`].
pub(super) fn value_button(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    width: f32,
    marker: impl Component,
) -> Entity {
    commands
        .spawn((marker, button(fonts, ButtonKind::Secondary, "")))
        .insert(Node {
            width: px(width),
            flex_shrink: 0.0,
            height: px(touchscreen.pick(36.0, 46.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border: px(1.5).all(),
            border_radius: BorderRadius::all(px(theme::RADIUS_SMALL)),
            ..default()
        })
        .id()
}

/// A tab of choices, one under the other. Returns the first one's button.
fn spawn_choices(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    body: Entity,
    choices: &[Choice],
) -> Entity {
    let list = column(commands, touchscreen, body);
    let mut first = None;
    for &choice in choices {
        let width = touchscreen.pick(160.0, 150.0);
        let value = value_button(commands, fonts, touchscreen, width, choice);
        commands.entity(value).observe(step_choice);
        first.get_or_insert(value);
        let label = (choice.label(), theme::TEXT);
        let row = row(commands, fonts, label, choice.help(), &[value]);
        commands.entity(list).add_child(row);
    }
    first.unwrap_or(body)
}

/// The table of bindings: which key, which other one and which gamepad button does what. Returns
/// its first place.
fn spawn_bindings(commands: &mut Commands, fonts: &Fonts, body: Entity) -> Entity {
    let caption = |text: &str, width: Val| {
        (
            Text::new(text),
            fonts.caption(13.5),
            theme::CAPTION_SPACING,
            TextColor(theme::TITLE),
            TextLayout::justify(Justify::Center),
            Node { width, ..default() },
        )
    };
    let mut first = None;
    // Fifteen actions since v0.1.70: two columns of them, driving on the left, the rest on the
    // right, so the dialog fits a screen 720 high.
    let columns = commands
        .spawn(Node {
            column_gap: px(28),
            ..default()
        })
        .id();
    commands.entity(body).add_child(columns);
    let (driving, rest) = Action::ALL.split_at(COLUMN_SPLIT);
    for (title, actions) in [(tr("DRIVING"), driving), (tr("MORE"), rest)] {
        let column = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            })
            .id();
        commands.entity(columns).add_child(column);
        commands.entity(column).with_children(|column| {
            column
                .spawn(Node {
                    column_gap: px(6),
                    align_items: AlignItems::End,
                    ..default()
                })
                .with_children(|header| {
                    header.spawn((
                        Text::new(title),
                        fonts.caption(13.5),
                        theme::CAPTION_SPACING,
                        TextColor(theme::TITLE),
                        Node {
                            width: px(LABEL_WIDTH),
                            ..default()
                        },
                    ));
                    header.spawn(caption(tr("KEY"), px(BIND_WIDTH)));
                    header.spawn(caption(tr("OR"), px(BIND_WIDTH)));
                    header.spawn(caption(tr("GAMEPAD"), px(BIND_WIDTH)));
                });
        });
        for &action in actions {
            let row = commands
                .spawn(Node {
                    column_gap: px(6),
                    // The same height whatever its name measures.
                    height: px(32),
                    align_items: AlignItems::Center,
                    ..default()
                })
                .id();
            commands.entity(row).with_child((
                Text::new(tr(action.label())),
                fonts.text(15.0, 600),
                TextLayout::no_wrap(),
                TextColor(theme::TEXT),
                Node {
                    width: px(LABEL_WIDTH),
                    ..default()
                },
            ));
            for input in Input::ALL {
                let bind = commands
                    .spawn((
                        BindButton { action, input },
                        button(fonts, ButtonKind::Secondary, ""),
                    ))
                    .insert(Node {
                        width: px(BIND_WIDTH),
                        height: px(32),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        border: px(1.5).all(),
                        border_radius: BorderRadius::all(px(theme::RADIUS_SMALL)),
                        ..default()
                    })
                    .observe(start_listening)
                    .id();
                first.get_or_insert(bind);
                commands.entity(row).add_child(bind);
            }
            commands.entity(column).add_child(row);
        }
    }
    commands.entity(body).with_children(|body| {
        // In a box of its own height, so the card does not jump as the line changes.
        body.spawn(Node {
            min_height: px(38),
            margin: UiRect::top(px(8)),
            ..default()
        })
        .with_child((
            Help,
            Text::default(),
            fonts.text(13.5, 400),
            TextColor(theme::TEXT_DIM),
        ));
    });
    first.unwrap_or(body)
}

/// The server's field: a host is enough. Returns the field.
fn spawn_server(
    commands: &mut Commands,
    fonts: &Fonts,
    touchscreen: Touchscreen,
    body: Entity,
    host: &str,
) -> Entity {
    let list = column(commands, touchscreen, body);
    let field = commands
        .spawn((HostField, text_field(fonts, "Server", host, MAX_HOST_CHARS)))
        .id();
    commands
        .entity(list)
        .with_child((
            Text::new(tr("The server to play on. A host is enough.")),
            fonts.text(16.5, 600),
            TextColor(theme::TEXT),
        ))
        .add_child(field)
        .with_child((
            HostHelp,
            Text::default(),
            fonts.text(13.5, 400),
            TextColor(theme::TEXT_FAINT),
        ));
    field
}

/// How tall a tab is at least, on a desk and on a phone: as the tallest one.
const TAB_HEIGHT: (f32, f32) = (374.0, 180.0);
/// How wide a place in the table of bindings is: "D-pad" and its arrow fit.
const BIND_WIDTH: f32 = 104.0;
/// How wide an action's name is in the table, and how many actions the first column holds.
const LABEL_WIDTH: f32 = 230.0;
const COLUMN_SPLIT: usize = 8;

/// Keeps what the dialog shows in step with what is stored, and with what it is listening for.
fn refresh(
    preferences: Res<StoredPreferences>,
    listening: Res<Listening>,
    binds: Query<(&BindButton, &Children)>,
    choices: Query<(&Choice, &Children)>,
    mut labels: Query<&mut Text, (With<ButtonLabel>, Without<Help>, Without<HostHelp>)>,
    mut help: Query<(&mut Text, &mut TextColor), (With<Help>, Without<HostHelp>)>,
    hosts: Query<&EditableText, With<HostField>>,
    mut host_help: Query<(&mut Text, &mut TextColor), With<HostHelp>>,
) {
    if let Ok(host) = hosts.single() {
        let (line, color) = host_line(&host.value().to_string());
        for (mut text, mut text_color) in &mut host_help {
            if text.0 != line {
                text.0 = line.clone();
            }
            text_color.0 = color;
        }
    }
    let preferences = preferences.get();
    let waiting = listening.current.as_ref();
    let mut set = |children: &Children, value: &str| {
        for child in children {
            if let Ok(mut text) = labels.get_mut(*child)
                && text.0 != value
            {
                text.0 = value.to_owned();
            }
        }
    };
    for (bind, children) in &binds {
        let listening_here = waiting
            .is_some_and(|listen| listen.action == bind.action && listen.input == bind.input);
        let label = if listening_here {
            tr("PRESS\u{2026}")
        } else {
            preferences.controls.of(bind.action).label(bind.input)
        };
        set(children, label);
    }
    for (choice, children) in &choices {
        set(children, tr(choice.value(preferences)));
    }

    let (line, color) = match waiting {
        Some(listen) if listen.input == Input::Gamepad => (
            trf(
                "Press the gamepad button for {action}. Start gives up, Backspace leaves it empty.",
                &[("action", &tr(listen.action.label()).to_lowercase())],
            ),
            theme::NEON,
        ),
        Some(listen) => (
            trf(
                "Press the key for {action}. Esc gives up, Backspace leaves it empty.",
                &[("action", &tr(listen.action.label()).to_lowercase())],
            ),
            theme::NEON,
        ),
        None => (
            tr(
                "Pick a place, then press the key or the button it should be. The left stick \
                 always steers.",
            )
            .to_owned(),
            theme::TEXT_DIM,
        ),
    };
    for (mut text, mut text_color) in &mut help {
        if text.0 != line {
            text.0 = line.clone();
        }
        text_color.0 = color;
    }
}

/// What the line under the server field says of what is typed in it.
fn host_line(typed: &str) -> (String, Color) {
    if typed.trim().is_empty() {
        return (
            trf(
                "Empty is the default, {host}.",
                &[("host", &default_host())],
            ),
            theme::TEXT_FAINT,
        );
    }
    match server_url(typed) {
        Some(url) => (trf("Plays on {url}", &[("url", &url)]), theme::TEXT_FAINT),
        None => (
            tr("Not an address: a host such as race.example.org, or localhost.").to_owned(),
            theme::AMBER,
        ),
    }
}

/// What changing the server takes: where it is remembered, the connection to move, and what the
/// last server said of the player, which the next one knows nothing of.
#[derive(bevy::ecs::system::SystemParam)]
struct ServerChange<'w> {
    preferences: ResMut<'w, StoredPreferences>,
    network: ResMut<'w, Network>,
    connection: ResMut<'w, Connection>,
    ladder: ResMut<'w, Ladder>,
}

impl ServerChange<'_> {
    /// Takes up what the player left in the server field. Something that is not an address
    /// changes nothing; nothing at all, or the default typed out, is the default.
    fn play_on(&mut self, typed: &str) {
        let typed = typed.trim();
        let chosen = (!typed.is_empty() && typed != default_host()).then(|| typed.to_owned());
        let Some(url) = server_url(chosen.as_deref().unwrap_or(&default_host())) else {
            return;
        };
        if self.preferences.get().host == chosen {
            // Untouched: a server asked for on the command line stays the one played on.
            return;
        }
        self.preferences
            .update(|preferences| preferences.host = chosen);
        if self.network.set_server(url, &mut self.connection) {
            *self.ladder = Ladder::default();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_server_line_says_where_the_game_will_play() {
        assert_eq!(host_line("localhost").0, "Plays on ws://localhost:8080/ws");
        assert_eq!(host_line("not an address").1, theme::AMBER);
        assert!(host_line("  ").0.starts_with("Empty is the default"));
    }

    fn keys(keys: &[KeyCode]) -> impl Iterator<Item = KeyCode> {
        keys.to_vec().into_iter()
    }

    fn buttons(buttons: &[GamepadButton]) -> impl Iterator<Item = GamepadButton> {
        buttons.to_vec().into_iter()
    }

    #[test]
    fn a_key_is_heard_for_a_key_and_a_button_for_a_button() {
        assert_eq!(
            hear(Input::Key, keys(&[KeyCode::KeyQ]), buttons(&[])),
            Some(Heard::Key(KeyCode::KeyQ))
        );
        assert_eq!(
            hear(Input::Gamepad, keys(&[]), buttons(&[GamepadButton::West])),
            Some(Heard::Button(GamepadButton::West))
        );
        // The other device is not an answer, and the dialog goes on listening.
        assert_eq!(
            hear(Input::Gamepad, keys(&[KeyCode::KeyQ]), buttons(&[])),
            None
        );
        assert_eq!(
            hear(Input::Alternate, keys(&[]), buttons(&[GamepadButton::West])),
            None
        );
    }

    /// What works the menus everywhere else can be bound here: the dialog is listening.
    #[test]
    fn the_keys_of_the_menus_can_be_bound() {
        for key in [KeyCode::Space, KeyCode::ArrowLeft] {
            assert_eq!(
                hear(Input::Key, keys(&[key]), buttons(&[])),
                Some(Heard::Key(key))
            );
        }
        assert_eq!(
            hear(Input::Gamepad, keys(&[]), buttons(&[GamepadButton::South])),
            Some(Heard::Button(GamepadButton::South))
        );
    }

    #[test]
    fn escape_and_start_give_up_and_backspace_unbinds() {
        assert_eq!(
            hear(Input::Key, keys(&[KeyCode::Escape]), buttons(&[])),
            Some(Heard::GiveUp)
        );
        assert_eq!(
            hear(Input::Gamepad, keys(&[]), buttons(&[GamepadButton::Start])),
            Some(Heard::GiveUp)
        );
        assert_eq!(
            hear(Input::Gamepad, keys(&[KeyCode::Backspace]), buttons(&[])),
            Some(Heard::Unbind)
        );
        // What the game keeps for itself is not heard.
        assert_eq!(hear(Input::Key, keys(&[KeyCode::F3]), buttons(&[])), None);
    }

    #[test]
    fn a_choice_steps_through_its_values_and_comes_round() {
        let mut preferences = Preferences::default();
        // Off by default since v1.0.0-rc4.
        assert_eq!(Choice::Vibration.value(&preferences), "OFF");
        Choice::Vibration.step(&mut preferences);
        assert_eq!(Choice::Vibration.value(&preferences), "ON");

        // Inverted by default since v1.0.0-rc.78, the user's word.
        for choice in [Choice::Roll, Choice::Pitch] {
            assert_eq!(choice.value(&preferences), "INVERTED");
            choice.step(&mut preferences);
            assert_eq!(choice.value(&preferences), "NORMAL");
        }

        assert_eq!(Choice::Side.value(&preferences), "LEFT");
        Choice::Side.step(&mut preferences);
        assert_eq!(Choice::Side.value(&preferences), "RIGHT");

        let first = Choice::Size.value(&preferences);
        for _ in 0..3 {
            Choice::Size.step(&mut preferences);
        }
        assert_eq!(Choice::Size.value(&preferences), first);
    }

    #[test]
    fn the_tabs_wrap_round_and_the_server_is_only_offered_on_the_first_screen() {
        let (desk, phone) = (Touchscreen(false), Touchscreen(true));
        assert_eq!(Tab::Controls.stepped(-1, desk, Screen::Login), Tab::Server);
        assert_eq!(Tab::Controls.stepped(-1, desk, Screen::Lobby), Tab::Sound);
        assert_eq!(Tab::Sound.stepped(1, phone, Screen::Login), Tab::Controls);
        assert_eq!(Tab::offered(desk, Screen::Login).count(), Tab::ALL.len());
    }

    #[test]
    fn a_tab_is_reset_alone() {
        let first = Preferences::default();
        let mut changed = first.clone();
        changed.controls.invert_roll = !first.controls.invert_roll;
        changed.controls.clear(Action::RearView, Input::Key);
        changed.vibration = !first.vibration;
        changed.audio.horns = 0;
        let before = changed.clone();

        Tab::Server.reset(&mut changed);
        assert_eq!(changed, before);
        Tab::Controls.reset(&mut changed);
        assert_ne!(changed.controls.invert_roll, first.controls.invert_roll);
        assert_eq!(changed.controls.rear_view, first.controls.rear_view);
        assert_eq!(changed.audio.horns, 0);
        Tab::Driving.reset(&mut changed);
        Tab::Sound.reset(&mut changed);
        assert_eq!(changed, first);
    }
}
