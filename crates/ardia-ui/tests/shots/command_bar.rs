use super::*;

pub(super) fn film_a_plugin_command_from_the_command_bar() {
    use ardia_state::omnibox::suggest::Suggestion;
    use ardia_state::windows::{CommandBarPlacementState, CommandBarState};
    use ardia_ui::plugins::commands::PluginCommandRegistry;
    use ardia_ui::window::browser_window::BrowserWindowView;
    const ACTION: &str = "plugin:youtube-summary/youtube-summary.active";
    let mut shot = Shot::open(|host, window| {
        let _ = host.store().dispatch(Action::NewTab {
            window: window.clone(),
            tab: NewTab {
                url: Some("https://www.youtube.com/watch?v=summary".into()),
                ..NewTab::default()
            },
        });
    });
    let store = Arc::clone(shot.host.store());
    let tab = store
        .snapshot()
        .active_tab(shot.window.as_str())
        .map(|tab| tab.id.clone())
        .expect("an active tab");
    shot.cx.update(|cx| {
        ardia_ui::keybindings::plugins::set_command_sink(
            Some(std::rc::Rc::new(
                move |owner: &str, command: &str, _: &mut gpui::App| {
                    eprintln!("plugin-command-bar: {owner} got {command}");
                    let _ = store.dispatch(Action::UpdatePage {
                        tab: tab.clone(),
                        update: ardia_state::PageUpdate {
                            title: Some(format!("{owner} got {command}")),
                            ..ardia_state::PageUpdate::default()
                        },
                    });
                },
            )),
            cx,
        );
        cx.default_global::<PluginCommandRegistry>().set_owner(
            "plugin:youtube-summary",
            vec![(
                "youtube-summary.active".to_owned(),
                "Summarize to Obsidian".to_owned(),
            )],
        );
    });
    let typed = shot
        .handle
        .downcast::<BrowserWindowView>()
        .expect("a browser window");
    let name = "plugin-command-bar";
    let mut n = 0;
    let mut film = |shot: &mut Shot, frames: usize| {
        for _ in 0..frames {
            shot.film_frame(name, n, 1400, 900);
            ardia_ui::sidebar::motion_clock::advance(FRAME);
            n += 1;
        }
    };
    film(&mut shot, 20);
    shot.act(Action::SetCommandBar {
        window: shot.window.clone(),
        state: CommandBarState {
            open: true,
            initial_text: String::new(),
            new_tab: None,
            placement: CommandBarPlacementState::Centred,
        },
    });
    film(&mut shot, 10);
    for letter in "summarize".split("").filter(|letter| !letter.is_empty()) {
        shot.cx
            .update_window(shot.handle, |_, window, cx| {
                window.dispatch_keystroke(gpui::Keystroke::parse(letter).expect("a letter"), cx);
            })
            .expect("the window is open");
        shot.settle();
        film(&mut shot, 3);
    }
    film(&mut shot, 20);
    let chosen = |shot: &mut Shot| {
        shot.cx.update(|cx| {
            typed.read(cx).is_ok_and(|view| {
                matches!(view.panel().chosen(), Some(Suggestion::Action { id, .. }) if id == ACTION)
            })
        })
    };
    let mut found = chosen(&mut shot);
    for _ in 0..12 {
        if found {
            break;
        }
        key(&mut shot, "down");
        film(&mut shot, 8);
        found = chosen(&mut shot);
    }
    eprintln!("plugin-command-bar: the plugin row is offered: {found}");
    film(&mut shot, 20);
    if found {
        key(&mut shot, "enter");
    } else {
        key(&mut shot, "escape");
    }
    film(&mut shot, 60);
}

pub(super) fn film_a_late_engine_reply_under_a_title_match() {
    use ardia_state::omnibox::suggest::Suggestion;
    use ardia_ui::window::browser_window::BrowserWindowView;
    const ATLAS: &str = "https://docs.example/reference";
    let mut shot = Shot::open(|host, window| {
        host.dispatch(Action::UpdateSettings {
            patch: SettingsPatch::new().set("addressBar", "toolbar"),
            from_sync: false,
        });
        let profile = host
            .store()
            .snapshot()
            .window(window.as_str())
            .map(|w| w.profile_id.clone())
            .expect("a profile");
        host.dispatch(Action::RecordVisit {
            profile,
            url: ATLAS.into(),
            title: "Atlas reference".into(),
            favicon: None,
        });
    });
    let view = shot
        .handle
        .downcast::<BrowserWindowView>()
        .expect("a browser window");
    let name = "late-engine-reply";
    let mut n = 0;
    let mut film = |shot: &mut Shot, frames: usize| {
        for _ in 0..frames {
            shot.film_frame(name, n, 1400, 900);
            ardia_ui::sidebar::motion_clock::advance(FRAME);
            n += 1;
        }
    };
    let top_row = |shot: &mut Shot| {
        shot.cx.update(|cx| {
            view.read(cx).ok().and_then(|view| {
                let panel = view.panel();
                panel
                    .result
                    .items
                    .get(panel.selected_index())
                    .and_then(Suggestion::url)
                    .map(str::to_owned)
            })
        })
    };
    film(&mut shot, 15);
    key(&mut shot, "cmd-l");
    film(&mut shot, 10);
    for letter in ["a", "t", "l", "a", "s"] {
        shot.cx
            .update_window(shot.handle, |_, window, cx| {
                window.dispatch_keystroke(gpui::Keystroke::parse(letter).expect("a letter"), cx);
            })
            .expect("the window is open");
        shot.settle();
        film(&mut shot, 4);
    }
    film(&mut shot, 45);
    eprintln!(
        "late-engine-reply: before the reply Enter opens {:?}",
        top_row(&mut shot)
    );
    let ask = shot
        .host
        .take_suggestion_asks()
        .pop()
        .expect("a search suggestion request");
    let _ = ask.answer.send(Some(
        r#"["atlas",["atlas obscura","atlas mountains","atlas shrugged"]]"#.to_owned(),
    ));
    shot.settle();
    film(&mut shot, 60);
    eprintln!(
        "late-engine-reply: after the reply Enter opens {:?}",
        top_row(&mut shot)
    );
    key(&mut shot, "enter");
    film(&mut shot, 60);
    let opened = shot
        .host
        .store()
        .snapshot()
        .active_tab(shot.window.as_str())
        .map(|tab| tab.url.clone());
    eprintln!("late-engine-reply: Enter opened {opened:?}");
}

pub(super) fn shoot_the_arc_command_bar() {
    use ardia_state::windows::{CommandBarPlacementState, CommandBarState};
    let parsed = ardia_theme::theme_file::parse_theme_file(
        "arc.json",
        include_str!("../../../../extras/themes/arc.json"),
    );
    assert!(parsed.problems.is_empty(), "{:?}", parsed.problems);
    ardia_theme::theme_look::set_active_look(parsed.look);
    ardia_theme::theme_file::set_base_theme(parsed.roles);
    let mut shot = Shot::open(|host, window| {
        titled_tabs(host, window, 5);
        host.dispatch(Action::UpdateSettings {
            patch: SettingsPatch::new()
                .set("addressBar", "sidebar")
                .set("commandBarPlacement", "centred")
                .set(
                    "customSiteSearches",
                    serde_json::json!([
                        {"id": "arc-c", "name": "Google AI", "keyword": "c",
                         "url": "https://www.google.com/search?q=%s&udm=50", "brandColor": "#FBBC05"},
                        {"id": "arc-c-uk", "name": "Гугл АІ", "keyword": "с",
                         "url": "https://www.google.com/search?q=%s&udm=50", "brandColor": "#FBBC05"}
                    ]),
                ),
            from_sync: false,
        });
    });
    let name = "arc-command";
    let open = |shot: &mut Shot| {
        shot.act(Action::SetCommandBar {
            window: shot.window.clone(),
            state: CommandBarState {
                open: true,
                initial_text: String::new(),
                new_tab: None,
                placement: CommandBarPlacementState::Centred,
            },
        });
        shot.settle();
    };
    let type_in = |shot: &mut Shot, keys: &'static str| {
        shot.cx
            .update_window(shot.handle, |_, window, cx| {
                window.dispatch_keystroke(gpui::Keystroke::parse(keys).expect("a key"), cx);
            })
            .expect("the window is open");
        shot.settle();
    };
    open(&mut shot);
    shot.film_frame(name, 0, 1440, 900);
    type_in(&mut shot, "c");
    shot.film_frame(name, 1, 1440, 900);
    assert!(
        drawn(&mut shot, "arc-scope-offer").is_some(),
        "Tab is offered"
    );
    type_in(&mut shot, "space");
    assert!(
        drawn(&mut shot, "arc-scope-pill").is_some(),
        "a space enters"
    );
    for key in ["h", "e", "l", "l", "o"] {
        type_in(&mut shot, key);
    }
    shot.film_frame(name, 2, 1440, 900);
    for _ in 0..6 {
        type_in(&mut shot, "backspace");
    }
    assert!(
        drawn(&mut shot, "arc-scope-pill").is_none(),
        "backspace leaves"
    );
    for _ in 0..3 {
        type_in(&mut shot, "backspace");
    }
    type_in(&mut shot, "с");
    type_in(&mut shot, "tab");
    assert!(
        drawn(&mut shot, "arc-scope-pill").is_some(),
        "Tab enters the Cyrillic key"
    );
    type_in(&mut shot, "backspace");
    type_in(&mut shot, "backspace");
    for key in ["y", "o", "u", "tab", "c", "a", "t"] {
        type_in(&mut shot, key);
    }
    assert!(
        drawn(&mut shot, "arc-scope-pill").is_some(),
        "Tab enters YouTube"
    );
    shot.film_frame(name, 3, 1440, 900);
    eprintln!("{name}: panel {:?}", bounds_of(&mut shot, "command-panel"));
    ardia_theme::theme_look::set_active_look(None);
    ardia_theme::theme_file::set_base_theme(None);
}
