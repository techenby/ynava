import { type PullRequest, PullRequestIcon, Statuses, repositoryName, withoutKey } from './pull-requests';
import StartAgentMenu, { type AgentTool } from './StartAgentMenu';

export interface Agent {
    name: string;
    project: string;
    tool: string;
}

export interface Links {
    pullRequests: PullRequest[];
    agents: Agent[];
    agentProject?: string | null;
}

interface Props {
    label: string;
    url: string;
    title: string;
    /** Shown only when it says more than the group the row is in, such as "BA Review" under "In progress". */
    status?: string | null;
    isProblem?: boolean;
    source?: 'jira' | 'trello';
    links: Links;
    agentTools?: AgentTool[];
}

/**
 * A task's row: its key and title, a marker while an agent works on it, its status when that's news, and the pull
 * requests that name it under it. Start agent takes the status's place while the row is hovered.
 */
export default function TaskRow({
    label,
    url,
    title,
    status = null,
    isProblem = false,
    source,
    links,
    agentTools = [],
}: Props) {
    // One agent per task: while one is running, there's nothing to start.
    const canStartAgent = Boolean(links.agentProject && source && agentTools.length > 0 && links.agents.length === 0);

    return (
        <li className="group/row text-[13px]">
            <div className="relative flex min-h-[39px] items-center gap-2.5 px-3 py-[9px]">
                <a
                    href={url}
                    target="_blank"
                    rel="noreferrer"
                    className="w-16 flex-none font-semibold whitespace-nowrap"
                >
                    {label}
                </a>
                <span className="min-w-0 truncate text-sm">{title}</span>
                <span className="flex-1" />
                {links.agents.length > 0 && (
                    <span
                        title={links.agents
                            .map((agent) => `Solo agent “${agent.name}”, running in ${agent.project}`)
                            .join('\n')}
                        className="inline-flex flex-none items-center gap-1.5 rounded-full bg-stone-100 px-2 py-0.5 text-xs whitespace-nowrap text-stone-500"
                    >
                        <span className="size-1.5 rounded-full bg-stone-900" />
                        Agent running
                    </span>
                )}
                {status &&
                    (isProblem ? (
                        <span
                            className={`text-xs font-semibold whitespace-nowrap text-[#f53003] ${canStartAgent ? 'group-hover/row:invisible' : ''}`}
                        >
                            {status}
                        </span>
                    ) : (
                        <span
                            className={`inline-flex h-5 items-center rounded-full bg-stone-100 px-2 text-xs whitespace-nowrap text-stone-500 ${canStartAgent ? 'group-hover/row:invisible' : ''}`}
                        >
                            {status}
                        </span>
                    ))}
                {canStartAgent && (
                    <span className="absolute top-1/2 right-3 -translate-y-1/2">
                        <StartAgentMenu
                            href={`/tasks/${label}/agents`}
                            agentTools={agentTools}
                            data={{ source: source!, project: links.agentProject!, title, url }}
                        />
                    </span>
                )}
            </div>

            {links.pullRequests.map((pull) => (
                <div key={pull.url} className="flex items-center gap-2.5 py-1.5 pr-3 pl-[86px]">
                    <PullRequestIcon />
                    <a href={pull.url} target="_blank" rel="noreferrer" className="whitespace-nowrap text-stone-500">
                        {repositoryName(pull.repository)} #{pull.number}
                    </a>
                    <span className="min-w-0 truncate">{withoutKey(pull.title, label)}</span>
                    <span className="flex-1" />
                    <Statuses statuses={pull.statuses} />
                </div>
            ))}
        </li>
    );
}
