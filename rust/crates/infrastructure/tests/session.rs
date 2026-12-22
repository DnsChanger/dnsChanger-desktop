mod common;

use common::FakeTools;
use dnsc_infrastructure::linux::session::is_local_user;

fn user(sessions: &[(&str, &str)]) -> bool {
    let tools = FakeTools::default();
    let ids: Vec<&str> = sessions.iter().map(|(id, _)| *id).collect();
    tools.answer(
        "loginctl show-user 1000 --property=Sessions --value",
        &format!("{}\n", ids.join(" ")),
    );

    for (id, properties) in sessions {
        tools.answer(
            &format!(
                "loginctl show-session {id} --property=Remote --property=State --property=Class"
            ),
            properties,
        );
    }

    is_local_user(&tools, 1000)
}

#[test]
fn an_active_local_session_is_allowed() {
    assert!(user(&[("2", "Remote=no\nState=active\nClass=user\n")]));
}

#[test]
fn any_one_local_session_is_enough() {
    assert!(user(&[
        ("7", "Remote=yes\nState=active\nClass=user\n"),
        ("2", "Remote=no\nState=active\nClass=user\n"),
    ]));
}

#[test]
fn everyone_else_is_refused() {
    for properties in [
        "Remote=yes\nState=active\nClass=user\n",
        "Remote=no\nState=closing\nClass=user\n",
        "Remote=no\nState=online\nClass=user\n",
        "Remote=no\nState=active\nClass=greeter\n",
        "",
    ] {
        assert!(!user(&[("2", properties)]), "{properties}");
    }

    assert!(!user(&[]));
}

#[test]
fn root_is_allowed_without_a_session() {
    assert!(is_local_user(&FakeTools::default(), 0));
}
