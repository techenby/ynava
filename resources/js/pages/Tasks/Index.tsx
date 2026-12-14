import { Heading, Text } from '@fluxui-dev/react';
import { ChevronDownIcon, ChevronUpIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import { type ReactNode, useState } from 'react';

import List from '../../components/List';
import { type AgentTool } from '../../components/StartAgentMenu';
import TaskRow, { type Links } from '../../components/TaskRow';
import AppLayout from '../../layouts/AppLayout';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';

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

/** Trello lists named like these hold work under way, or work ready to ship. */
const doing = /doing|progress|review/i;
const ready = /^ready/i;

export default function Index({ agentTools, notices, ...props }: Props) {
    const jira = readyOr(props.jira, { inProgress: [], toDo: [] });
    const trello = readyOr(props.trello, []);
    const boards = (trello ?? []).filter((board) => board.cards.length > 0);
    const emptyBoards = (trello ?? []).filter((board) => board.cards.length === 0);
    const cards = boards.flatMap((board) => board.cards);

    const blocked = jira.inProgress.filter((ticket) => ticket.isBlocked).length;
    const readyCount =
        jira.inProgress.filter((ticket) => ready.test(ticket.status)).length +
        cards.filter((card) => ready.test(card.list)).length;
    const inProgress =
        jira.inProgress.filter((ticket) => !ticket.isBlocked && !ready.test(ticket.status)).length +
        cards.filter((card) => doing.test(card.list)).length;
    const projects = [...Map.groupBy([...jira.inProgress, ...jira.toDo], (ticket) => project(ticket.key)).keys()];

    return (
        <>
            <Head title="Tasks" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Tasks
                </Heading>
                <Text size="sm" className="mt-1 text-xs text-stone-500">
                    {inProgress} in progress · {readyCount} ready
                    {blocked > 0 && (
                        <>
                            {' · '}
                            <span className="font-semibold text-[#f53003]">{blocked} blocked</span>
                        </>
                    )}
                </Text>
            </header>

            {notices.map((notice) => (
                <Text key={notice} size="sm" className="mt-3 text-[#f53003]">
                    {notice} Links to PRs and agents, and starting agents, are unavailable until it's back.
                </Text>
            ))}

            {errorOf(props.jira) !== null ? (
                <Source name="Jira" count={0}>
                    <List empty="" error={errorOf(props.jira)}>
                        {[]}
                    </List>
                </Source>
            ) : (
                projects.map((key) => {
                    const started = jira.inProgress.filter((ticket) => project(ticket.key) === key);
                    const next = jira.toDo.filter((ticket) => project(ticket.key) === key);

                    return (
                        <Source key={key} name={key} kind="Jira" count={started.length + next.length}>
                            <TicketGroup title="In progress" tickets={started} agentTools={agentTools} />
                            <TicketGroup title="To do" tickets={next} agentTools={agentTools} />
                        </Source>
                    );
                })
            )}

            {errorOf(props.trello) !== null ? (
                <Source name="Trello" count={0}>
                    <List empty="" error={errorOf(props.trello)}>
                        {[]}
                    </List>
                </Source>
            ) : trello === null ? (
                <Text size="sm" className="mt-7 text-stone-500">
                    Add TRELLO_KEY, TRELLO_TOKEN and TRELLO_BOARDS to .env to see Trello cards here.
                </Text>
            ) : (
                boards.map((board) => <BoardSource key={board.url} board={board} agentTools={agentTools} />)
            )}

            {emptyBoards.length > 0 && (
                <p className="mt-7 text-[13px] text-stone-500">
                    {sentence(emptyBoards.map((board) => board.name))} {emptyBoards.length === 1 ? 'has' : 'have'} no
                    open cards.
                </p>
            )}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

/** A source's heading, such as "AC · Jira 5", with its groups under it. */
function Source({
    name,
    kind,
    count,
    children,
}: {
    name: ReactNode;
    kind?: string;
    count: number;
    children: ReactNode;
}) {
    return (
        // A board after another sits under a rule, further off, so its status groups don't read as the last one's.
        <section className="mt-7 [section+&]:mt-12 [section+&]:border-t [section+&]:border-stone-200 [section+&]:pt-7">
            <h2 className="mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase [section+section>&]:mb-3">
                {name}
                {kind && <span className="font-normal tracking-normal normal-case"> · {kind}</span>}
                <span className="ml-1.5 font-normal tracking-normal">{count}</span>
            </h2>
            {children}
        </section>
    );
}

function Group({ title, count, children }: { title: string; count: number; children: ReactNode }) {
    return (
        <>
            <h3 className="mt-4 mb-2 flex items-baseline gap-1.5 text-xs font-normal text-stone-500 [h2+&]:mt-0">
                {title}
                <span className="font-normal">{count}</span>
            </h3>
            {children}
        </>
    );
}

function TicketGroup({ title, tickets, agentTools }: { title: string; tickets: Ticket[]; agentTools: AgentTool[] }) {
    if (tickets.length === 0) {
        return null;
    }

    return (
        <Group title={title} count={tickets.length}>
            <List empty="">
                {tickets.map((ticket) => (
                    <TaskRow
                        key={ticket.key}
                        label={ticket.key}
                        url={ticket.url}
                        title={ticket.summary}
                        // Under "In progress" or "To do", a status of the same name says nothing new.
                        status={ticket.status.toLowerCase() === title.toLowerCase() ? null : ticket.status}
                        isProblem={ticket.isBlocked}
                        source="jira"
                        links={ticket}
                        agentTools={agentTools}
                    />
                ))}
            </List>
        </Group>
    );
}

function BoardSource({ board, agentTools }: { board: Board; agentTools: AgentTool[] }) {
    const lists = Map.groupBy(board.cards, (card) => card.list);

    return (
        <Source
            name={
                <a href={board.url} target="_blank" rel="noreferrer">
                    {board.name}
                </a>
            }
            kind="Trello"
            count={board.cards.length}
        >
            {[...lists].map(([list, cards]) => (
                <Group key={list} title={list} count={cards.length}>
                    <CardList collapsed={/^backlog$/i.test(list.trim())} cards={cards} agentTools={agentTools} />
                </Group>
            ))}
        </Source>
    );
}

/** A list's cards, or for a backlog, one row saying how many are hidden until it's opened. */
function CardList({ cards, collapsed, agentTools }: { cards: Card[]; collapsed: boolean; agentTools: AgentTool[] }) {
    const [isOpen, setOpen] = useState(!collapsed);
    const toggle = (
        <button
            type="button"
            onClick={() => setOpen(!isOpen)}
            className="ml-auto inline-flex items-center gap-1 text-stone-900"
        >
            {isOpen ? 'Hide' : 'Show'}
            {isOpen ? (
                <ChevronUpIcon className="size-3.5 text-stone-500" />
            ) : (
                <ChevronDownIcon className="size-3.5 text-stone-500" />
            )}
        </button>
    );

    if (!isOpen) {
        return (
            <List empty="">
                {[
                    <li key="hidden" className="flex items-center gap-2.5 px-3 py-[9px] text-[13px] text-stone-500">
                        {cards.length} cards, hidden
                        {toggle}
                    </li>,
                ]}
            </List>
        );
    }

    return (
        <List empty="">
            {[
                ...cards.map((card) => (
                    <TaskRow
                        key={card.url}
                        label={card.key}
                        url={card.url}
                        title={card.name}
                        source="trello"
                        links={card}
                        agentTools={agentTools}
                    />
                )),
                ...(collapsed
                    ? [
                          <li key="hide" className="flex px-3 py-[9px] text-[13px]">
                              {toggle}
                          </li>,
                      ]
                    : []),
            ]}
        </List>
    );
}

/** The Jira project of a ticket key, such as "AC" for AC-184. */
function project(key: string): string {
    return key.split('-')[0];
}

/** "A", "A and B", or "A, B and C". */
function sentence(names: string[]): string {
    return names.length < 2 ? names.join('') : `${names.slice(0, -1).join(', ')} and ${names.at(-1)}`;
}
