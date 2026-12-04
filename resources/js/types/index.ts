// The props the Rust handlers send, by the names they're sent with.

export interface Rail {
    clients: { id: number; name: string; initials: string; is_current: boolean }[];
    is_home: boolean;
    is_settings: boolean;
}

export interface SharedProps {
    rail: Rail;
    status: string | null;
    error: string | null;
    [key: string]: unknown;
}

export interface Client {
    id: number;
    name: string;
    initials: string | null;
    synced_at: string | null;
    created_at: string | null;
}

export interface SourceStatus {
    name: 'GitHub' | 'Jira' | 'Trello';
    state: 'syncing' | 'synced' | 'failed' | 'waiting';
    error: string | null;
}

export interface SyncLine {
    is_syncing: boolean;
    sources: SourceStatus[];
    names: string;
    synced_ago: string | null;
}

export interface Repo {
    id: number;
    full_name: string;
    name: string;
}

export type TaskStage = 'in_review' | 'in_progress' | 'to_do' | 'done';

export interface Signal {
    parts: { text: string; is_bad: boolean }[];
}

export interface PullRequestRow {
    id: number;
    repo_name: string;
    number: number;
    title: string;
    url: string;
    author: string | null;
    branch: string | null;
    task_label: string | null;
    is_changed: boolean;
    checks_running: boolean;
    state: 'open' | 'draft' | 'merged' | 'closed';
    signal: Signal;
}

export interface TaskRow {
    id: number;
    label: string;
    title: string;
    url: string | null;
    assignee: string | null;
    assignee_avatar_url: string | null;
    stage: TaskStage;
    source: 'jira' | 'trello';
    pull_requests: PullRequestRow[];
    change_note: string | null;
    changed_ago: string | null;
    as_of: string | null;
    refreshed_ago: string | null;
}

export interface StageGroup {
    stage: TaskStage;
    label: string;
    tasks: TaskRow[];
}

export interface WorkList {
    attention: PullRequestRow[];
    groups: StageGroup[];
    task_count: number;
    open_pull_request_count: number;
    attention_count: number;
    assignees: string[];
    unlinked: PullRequestRow[];
    is_empty: boolean;
    open_pull_requests: PullRequestRow[];
    tasks: { id: number; label: string; title: string }[];
}

export interface Filters {
    assignee: string | null;
    status: string | null;
    repo: number | null;
}
