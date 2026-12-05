// The app's routes, in one place so pages don't spell out paths themselves.
export const routes = {
    clients: {
        index: () => '/clients',
        store: () => '/clients',
        show: (client: number) => `/clients/${client}`,
        edit: (client: number) => `/clients/${client}/edit`,
        update: (client: number) => `/clients/${client}`,
        taskPreview: (client: number) => `/clients/${client}/task-preview`,
        destroy: (client: number) => `/clients/${client}`,
        syncs: (client: number) => `/clients/${client}/syncs`,
        repos: (client: number) => `/clients/${client}/repos`,
        tasks: (client: number) => `/clients/${client}/tasks`,
        seen: (client: number) => `/clients/${client}/seen`,
    },
    repos: { destroy: (repo: number) => `/repos/${repo}` },
    tasks: {
        destroy: (task: number) => `/tasks/${task}`,
        sync: (task: number) => `/tasks/${task}/sync`,
        pullRequests: (task: number) => `/tasks/${task}/pull-requests`,
        seen: (task: number) => `/tasks/${task}/seen`,
        agents: (task: number) => `/tasks/${task}/agents`,
    },
    pullRequests: {
        update: (pullRequest: number) => `/pull-requests/${pullRequest}`,
        destroy: (pullRequest: number) => `/pull-requests/${pullRequest}`,
    },
    settings: {
        show: () => '/settings',
        update: () => '/settings',
    },
};
