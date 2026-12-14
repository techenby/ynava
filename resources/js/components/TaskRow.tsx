import { TicketIcon, ViewColumnsIcon } from '@fluxui-dev/react/icons';

import { type PullRequest, PullRequestIcon, Signal, repositoryName, withoutKey } from './pull-requests';
import { Reference, RowTitle, outlineButton, row, rowIcon } from './rows';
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
 * A task's row: its title and key, a marker while an agent works on it, its status when that's news, and the pull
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
    const hidesOnHover = canStartAgent ? 'group-hover/row:invisible' : '';

    return (
        <li className="group/row">
            <div className={`relative ${row} min-h-11`}>
                {source === 'trello' ? <ViewColumnsIcon className={rowIcon} /> : <TicketIcon className={rowIcon} />}
                <div className="flex min-w-0 items-center gap-2">
                    <RowTitle href={url}>{title}</RowTitle>
                    <Reference>{label}</Reference>
                </div>
                {links.agents.length > 0 ? (
                    <span
                        title={links.agents
                            .map((agent) => `Solo agent “${agent.name}”, running in ${agent.project}`)
                            .join('\n')}
                        className="inline-flex h-5 items-center gap-1.5 justify-self-start rounded-full bg-stone-100 px-2 text-xs whitespace-nowrap text-stone-500"
                    >
                        <span className="size-1.5 rounded-full bg-stone-900" />
                        Agent running
                    </span>
                ) : (
                    <span />
                )}
                {status === null ? (
                    <span />
                ) : isProblem ? (
                    <span
                        className={`justify-self-end text-xs font-semibold whitespace-nowrap text-[#f53003] ${hidesOnHover}`}
                    >
                        {status}
                    </span>
                ) : (
                    <span
                        className={`inline-flex h-5 items-center justify-self-end rounded-full bg-stone-100 px-2 text-xs whitespace-nowrap text-stone-500 ${hidesOnHover}`}
                    >
                        {status}
                    </span>
                )}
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
                <PullRequestRow key={pull.url} pull={pull} taskKey={label} />
            ))}
        </li>
    );
}

/** A pull request under its task: what it needs from you in the status column, the rest after its number. */
function PullRequestRow({ pull, taskKey }: { pull: PullRequest; taskKey: string }) {
    const signal = pull.statuses.find((status) => status.tone !== 'neutral');
    const details = pull.statuses.filter((status) => status.tone === 'neutral').map((status) => status.label);

    return (
        <div className={`${row} -mt-1.5 min-h-9 pb-1.5 pl-9`}>
            <PullRequestIcon className={rowIcon} />
            <div className="flex min-w-0 items-center gap-2">
                <RowTitle href={pull.url} small>
                    {withoutKey(pull.title, taskKey)}
                </RowTitle>
                <Reference>{[`${repositoryName(pull.repository)} #${pull.number}`, ...details].join(' · ')}</Reference>
            </div>
            {signal ? <Signal status={signal} /> : <span />}
            {signal?.tone === 'ready' ? (
                <a href={pull.url} target="_blank" rel="noreferrer" className={outlineButton}>
                    Merge
                </a>
            ) : signal?.label.includes('Checks failing') ? (
                <a href={`${pull.url}/checks`} target="_blank" rel="noreferrer" className={outlineButton}>
                    View checks
                </a>
            ) : (
                <span />
            )}
        </div>
    );
}
