use app::services::jira;
use app::services::tickets::TicketRef;

#[test]
fn reads_the_ticket_from_the_jira_cli_json() {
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

#[test]
fn tells_jira_keys_from_trello_card_links() {
    assert_eq!(
        TicketRef::parse(" abc-123 "),
        Some(TicketRef::Jira("ABC-123".into()))
    );
    assert_eq!(
        TicketRef::parse("https://trello.com/c/AbCd1234/12-write-the-integration"),
        Some(TicketRef::Trello("AbCd1234".into()))
    );
    assert_eq!(
        TicketRef::parse("trello.com/c/AbCd1234"),
        Some(TicketRef::Trello("AbCd1234".into()))
    );
    assert_eq!(
        TicketRef::parse("https://trello.com/b/XyZ98765/board"),
        None
    );
    assert_eq!(TicketRef::parse("ABC"), None);
}
