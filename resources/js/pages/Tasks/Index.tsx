import { Heading, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import { type PullRequest, PullRequestIcon, Statuses, repositoryName } from '../../components/pull-requests';
import StartAgentMenu, { type AgentTool } from '../../components/StartAgentMenu';
import List from '../../components/List';
import AppLayout from '../../layouts/AppLayout';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';

interface Agent {
    name: string;
    project: string;
}

interface Links {
    pullRequests: PullRequest[];
    agents: Agent[];
    agentProject: string | null;
}

interface Ticket extends Links {
    key: string;
    summary: string;
    status: string;
    isBlocked: boolean;
    url: string;
}

interface Card extends Links {
    key: string;
    number: number;
    name: string;
    list: string;
    url: string;
}

interface Board {
    name: string;
    url: string;
    cards: Card[];
}

interface Props {
    jira: Loaded<{
        inProgress: Ticket[];
        toDo: Ticket[];
    }>;
    trello: Loaded<Board[] | null>;
    agentTools: AgentTool[];
    notices: string[];
}

export default function Index({ agentTools, notices, ...props }: Props) {
    const jira = readyOr(props.jira, { inProgress: [], toDo: [] });
    const jiraError = errorOf(props.jira);
    const trelloError = errorOf(props.trello);
    const trello = readyOr(props.trello, []);
    const blocked = jira.inProgress.filter((ticket) => ticket.isBlocked).length;

    return (
        <>
            <Head title="Tasks" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Tasks
                </Heading>
                <Text size="sm" className="mt-1 text-stone-500">
                    {jira.inProgress.length} in progress · {jira.toDo.length} to do
                    {blocked > 0 && (
                        <>
                            {' · '}
                            <span className="text-[#f53003]">{blocked} blocked</span>
                        </>
                    )}
                </Text>
            </header>

            {notices.map((notice) => (
                <Text key={notice} size="sm" className="mt-3 text-[#f53003]">
                    {notice} Links to PRs and agents, and starting agents, are unavailable until it's back.
                </Text>
            ))}

            {jiraError !== null ? (
                <Section title="Jira" count={0} empty="" error={jiraError}>
                    {[]}
                </Section>
            ) : (
                <>
                    <TicketSection
                        title="In progress"
                        tickets={jira.inProgress}
                        agentTools={agentTools}
                        empty="Nothing in progress."
                    />
                    <TicketSection
                        title="To do"
                        tickets={jira.toDo}
                        agentTools={agentTools}
                        empty="Nothing to do next."
                    />
                </>
            )}

            {trelloError !== null ? (
                <Section title="Trello" count={0} empty="" error={trelloError}>
                    {[]}
                </Section>
            ) : trello === null ? (
                <Text size="sm" className="mt-7 text-stone-500">
                    Add TRELLO_KEY, TRELLO_TOKEN and TRELLO_BOARDS to .env to see Trello cards here.
                </Text>
            ) : (
                trello.map((board) => <BoardSection key={board.url} board={board} agentTools={agentTools} />)
            )}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function TicketSection({
    title,
    tickets,
    agentTools,
    empty,
}: {
    title: string;
    tickets: Ticket[];
    agentTools: AgentTool[];
    empty: string;
}) {
    return (
        <Section title={title} count={tickets.length} empty={empty}>
            {tickets.map((ticket) => (
                <Task
                    key={ticket.key}
                    label={ticket.key}
                    url={ticket.url}
                    title={ticket.summary}
                    status={ticket.status}
                    isProblem={ticket.isBlocked}
                    source="jira"
                    links={ticket}
                    agentTools={agentTools}
                />
            ))}
        </Section>
    );
}

function BoardSection({ board, agentTools }: { board: Board; agentTools: AgentTool[] }) {
    return (
        <Section
            title={
                <a href={board.url} target="_blank" rel="noreferrer">
                    {board.name}
                </a>
            }
            count={board.cards.length}
            empty="No open cards."
        >
            {board.cards.map((card) => (
                <Task
                    key={card.url}
                    label={card.key}
                    url={card.url}
                    title={card.name}
                    status={card.list}
                    source="trello"
                    links={card}
                    agentTools={agentTools}
                />
            ))}
        </Section>
    );
}

function Section({
    title,
    count,
    empty,
    error = null,
    children,
}: {
    title: ReactNode;
    count: number;
    empty: string;
    error?: string | null;
    children: ReactNode[];
}) {
    return (
        <section>
            <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                {title}
                <span className="ml-1.5 font-normal tracking-normal">{count}</span>
            </h2>

            <List empty={empty} error={error}>
                {children}
            </List>
        </section>
    );
}

interface TaskProps {
    label: string;
    url: string;
    title: string;
    status: string;
    isProblem?: boolean;
    source: 'jira' | 'trello';
    links: Links;
    agentTools: AgentTool[];
}

function Task({ label, url, title, status, isProblem = false, source, links, agentTools }: TaskProps) {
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
                {links.agentProject && (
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
