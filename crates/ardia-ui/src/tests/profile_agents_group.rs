use ardia_state::{Action, ProfileId};
use gpui::TestAppContext;

use super::support::{Browser, dot_selector, profile_of};
use crate::msg::MenuTarget;
use crate::popovers::context_menu::MenuEntry;
use crate::sidebar::footer::{
    AGENTS_GROUP_KEY, StripSlot, agents_group_id, expanded_order, is_agent_profile, strip_slots,
};

#[test]
fn agent_profiles_are_known_by_their_name() {
    assert!(is_agent_profile("p-mal"));
    assert!(is_agent_profile("p-fridman-properties"));
    assert!(is_agent_profile("Агенти"));
    assert!(!is_agent_profile("Coaching"));
    assert!(!is_agent_profile("Mem"));
    assert!(!is_agent_profile("pp-mal"));
}

#[test]
fn agent_profiles_fold_into_one_slot_at_the_first_of_them() {
    let names = ["Coaching", "Стратег", "Агенти", "p-mal", "Mem", "p-vhr"];
    assert_eq!(
        strip_slots(&names),
        vec![
            StripSlot::Profile(0),
            StripSlot::Profile(1),
            StripSlot::Agents(vec![2, 3, 5]),
            StripSlot::Profile(4),
        ],
        "every slot keeps its index into the full profile order"
    );
}

#[test]
fn one_agent_profile_alone_is_not_folded() {
    let names = ["Coaching", "p-mal", "Mem"];
    assert_eq!(
        strip_slots(&names),
        vec![
            StripSlot::Profile(0),
            StripSlot::Profile(1),
            StripSlot::Profile(2),
        ]
    );
}

#[test]
fn a_reorder_of_the_cells_gives_back_the_full_order() {
    let a = ProfileId::new("a");
    let b = ProfileId::new("b");
    let m1 = ProfileId::new("m1");
    let m2 = ProfileId::new("m2");
    let cells = vec![agents_group_id(), a.clone(), b.clone()];
    assert_eq!(
        expanded_order(&cells, &[m1.clone(), m2.clone()]),
        vec![m1, m2, a, b]
    );
}

struct Agents {
    browser: Browser,
    home: ProfileId,
    agents: Vec<ProfileId>,
    after: ProfileId,
}

fn with_agents(cx: &mut TestAppContext) -> Agents {
    let browser = Browser::open(cx);
    let home = profile_of(&browser);
    for name in ["Агенти", "p-mal", "p-vhr", "Mem"] {
        browser.act(
            cx,
            Action::CreateProfile {
                name: name.into(),
                color: None,
                icon: None,
            },
        );
    }
    let state = browser.state();
    let by_name = |name: &str| {
        state
            .profile_order
            .iter()
            .find(|id| state.profile(id.as_str()).is_some_and(|p| p.name == name))
            .cloned()
            .expect("the profile exists")
    };
    let agents = vec![by_name("Агенти"), by_name("p-mal"), by_name("p-vhr")];
    let after = by_name("Mem");
    browser.redraw(cx);
    Agents {
        browser,
        home,
        agents,
        after,
    }
}

fn group_selector() -> &'static str {
    Box::leak(format!("profile-dot:{AGENTS_GROUP_KEY}").into_boxed_str())
}

#[gpui::test]
fn the_switcher_shows_one_agents_cell_instead_of_a_cell_per_agent(cx: &mut TestAppContext) {
    let t = with_agents(cx);
    assert!(
        t.browser.bounds(cx, group_selector()).is_some(),
        "the «Агенти» cell is on the switcher"
    );
    for id in &t.agents {
        assert!(
            t.browser.bounds(cx, dot_selector(id)).is_none(),
            "agent profile {id} has no cell of its own"
        );
    }
    assert!(t.browser.bounds(cx, dot_selector(&t.home)).is_some());
    assert!(t.browser.bounds(cx, dot_selector(&t.after)).is_some());
    assert_eq!(
        t.browser.state().profile_order.len(),
        5,
        "the state keeps every profile"
    );
}

#[gpui::test]
fn a_click_on_the_agents_cell_opens_the_list_of_agent_profiles(cx: &mut TestAppContext) {
    let t = with_agents(cx);
    t.browser.click(cx, group_selector());
    let menu = t.browser.view(cx, |view| view.ui.menu.clone());
    assert!(
        matches!(menu, Some((MenuTarget::AgentProfiles, _))),
        "the click opens the agents menu: {menu:?}"
    );
    assert_eq!(
        profile_of(&t.browser),
        t.home,
        "the click alone switches nothing"
    );
    let state = t.browser.state();
    let window = state
        .window(t.browser.window.as_str())
        .expect("window")
        .clone();
    let entries = crate::popovers::menu_items::agent_profile_items(&state, &window);
    let titles: Vec<String> = entries
        .iter()
        .filter_map(|entry| match entry {
            MenuEntry::Item(item) => Some(item.title.to_string()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, vec!["Агенти", "p-mal", "p-vhr"]);
}

#[gpui::test]
fn a_click_on_a_cell_after_the_agents_cell_switches_to_that_profile(cx: &mut TestAppContext) {
    let t = with_agents(cx);
    t.browser.click(cx, dot_selector(&t.after));
    assert_eq!(
        profile_of(&t.browser),
        t.after,
        "the cell after the folded agents still opens its own profile"
    );
}

#[gpui::test]
fn the_agents_cell_stays_on_screen_when_an_agent_profile_is_active(cx: &mut TestAppContext) {
    let t = with_agents(cx);
    t.browser.act(
        cx,
        Action::SwitchProfile {
            window: t.browser.window.clone(),
            profile: t.agents[1].clone(),
        },
    );
    t.browser.redraw(cx);
    assert_eq!(profile_of(&t.browser), t.agents[1]);
    assert!(t.browser.bounds(cx, group_selector()).is_some());
    assert!(t.browser.bounds(cx, dot_selector(&t.agents[1])).is_none());
}
