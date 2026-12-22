//! Who may ask the service for a change: the same people Windows calls interactive users.

use super::tool::Tools;

/// Root, or a user with an active session at this computer.
pub fn is_local_user(tools: impl Tools, uid: u32) -> bool {
    if uid == 0 {
        return true;
    }

    let Ok(sessions) = tools.run(
        "loginctl",
        &[
            "show-user",
            &uid.to_string(),
            "--property=Sessions",
            "--value",
        ],
    ) else {
        return false;
    };

    sessions.split_whitespace().any(|session| {
        tools
            .run(
                "loginctl",
                &[
                    "show-session",
                    session,
                    "--property=Remote",
                    "--property=State",
                    "--property=Class",
                ],
            )
            .is_ok_and(|properties| {
                ["Remote=no", "State=active", "Class=user"]
                    .iter()
                    .all(|wanted| properties.lines().any(|line| line == *wanted))
            })
    })
}
