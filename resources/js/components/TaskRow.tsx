import { type PullRequest, PullRequestIcon, Statuses, repositoryName } from './pull-requests';
import StartAgentMenu, { type AgentTool } from './StartAgentMenu';

export interface Agent {
    name: string;
    project: string;
}

export interface Links {
    pullRequests: PullRequest[];
    agents: Agent[];
    agentProject?: string | null;
}

interface TaskProps {
    label: string;
    url: string;
    title: string;
    status: string;
    isProblem?: boolean;
    source?: 'jira' | 'trello';
    links: Links;
    agentTools?: AgentTool[];
}

/** A task's row, with its running agents, a way to start one when its source is mapped to a Solo project, and its pull requests under it. */
export default function TaskRow({
    label,
    url,
    title,
    status,
    isProblem = false,
    source,
    links,
    agentTools = [],
}: TaskProps) {
    return (
        <li className="text-[13px]">
            <div className="group/row flex items-center gap-2.5 px-3 py-[9px]">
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
                {links.agents.map((agent) => (
                    <span
                        key={agent.name}
                        title={`Running in ${agent.project}`}
                        className="inline-flex flex-none items-center gap-1.5 rounded-full bg-stone-100 px-2 py-0.5 text-xs whitespace-nowrap text-stone-500"
                    >
                        <span className="size-1.5 rounded-full bg-stone-900" />
                        {agent.name}
                    </span>
                ))}
                <span className={`text-xs whitespace-nowrap ${isProblem ? 'text-[#f53003]' : 'text-stone-500'}`}>
                    {status}
                </span>
                {links.agentProject && source && (
                    <StartAgentMenu
                        href={`/tasks/${label}/agents`}
                        agentTools={agentTools}
                        data={{ source, project: links.agentProject, title, url }}
                    />
                )}
            </div>

            {links.pullRequests.map((pull) => (
                <div key={pull.url} className="flex items-center gap-2.5 py-1.5 pr-3 pl-[86px]">
                    <PullRequestIcon />
                    <a href={pull.url} target="_blank" rel="noreferrer" className="whitespace-nowrap text-stone-500">
                        {repositoryName(pull.repository)} #{pull.number}
                    </a>
                    <span className="min-w-0 truncate">{pull.title}</span>
                    <span className="flex-1" />
                    <Statuses statuses={pull.statuses} />
                </div>
            ))}
        </li>
    );
}
