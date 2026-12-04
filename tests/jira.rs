use app::services::jira;

#[test]
fn reads_the_ticket_from_the_cli_json() {
    let ticket = jira::parse_issue(include_str!("fixtures/jira-issue-view.json")).unwrap();

    assert_eq!(ticket.key, "ABC-123");
    assert_eq!(ticket.title, "Events: attendees can download their badge");
    assert_eq!(ticket.status.as_deref(), Some("In Progress"));
    assert_eq!(
        ticket.assignee, None,
        "an unassigned ticket has an empty displayName"
    );
    assert_eq!(
        ticket.url.as_deref(),
        Some("https://acme.atlassian.net/browse/ABC-123")
    );
}
