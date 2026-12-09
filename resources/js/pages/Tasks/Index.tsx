import { Heading, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import AppLayout from '../../layouts/AppLayout';

interface Ticket {
    key: string;
    summary: string;
    status: string;
    isBlocked: boolean;
    url: string;
}

interface Card {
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
    jira: {
        inProgress: Ticket[];
        toDo: Ticket[];
    };
    trello: Board[] | null;
}

export default function Index({ jira, trello }: Props) {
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

            <Section title="In progress" tickets={jira.inProgress} empty="Nothing in progress." />
            <Section title="To do" tickets={jira.toDo} empty="Nothing to do next." />

            {trello === null ? (
                <Text size="sm" className="mt-7 text-stone-500">
                    Add TRELLO_KEY, TRELLO_TOKEN and TRELLO_BOARDS to .env to see Trello cards here.
                </Text>
            ) : (
                trello.map((board) => <BoardSection key={board.url} board={board} />)
            )}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function Section({ title, tickets, empty }: { title: string; tickets: Ticket[]; empty: string }) {
    return (
        <section>
            <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                {title}
                <span className="ml-1.5 font-normal tracking-normal">{tickets.length}</span>
            </h2>

            <ul className="divide-y divide-stone-200 rounded-[10px] border border-stone-200 bg-white">
                {tickets.length === 0 ? (
                    <li className="px-3 py-2.5 text-sm text-stone-500">{empty}</li>
                ) : (
                    tickets.map((ticket) => (
                        <li key={ticket.key} className="flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
                            <a
                                href={ticket.url}
                                target="_blank"
                                rel="noreferrer"
                                className="w-16 flex-none font-semibold whitespace-nowrap"
                            >
                                {ticket.key}
                            </a>
                            <span className="min-w-0 truncate text-sm">{ticket.summary}</span>
                            <span className="flex-1" />
                            <span
                                className={`text-xs whitespace-nowrap ${ticket.isBlocked ? 'text-[#f53003]' : 'text-stone-500'}`}
                            >
                                {ticket.status}
                            </span>
                        </li>
                    ))
                )}
            </ul>
        </section>
    );
}

function BoardSection({ board }: { board: Board }) {
    return (
        <section>
            <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                <a href={board.url} target="_blank" rel="noreferrer">
                    {board.name}
                </a>
                <span className="ml-1.5 font-normal tracking-normal">{board.cards.length}</span>
            </h2>

            <ul className="divide-y divide-stone-200 rounded-[10px] border border-stone-200 bg-white">
                {board.cards.length === 0 ? (
                    <li className="px-3 py-2.5 text-sm text-stone-500">No open cards.</li>
                ) : (
                    board.cards.map((card) => (
                        <li key={card.url} className="flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
                            <a
                                href={card.url}
                                target="_blank"
                                rel="noreferrer"
                                className="w-16 flex-none font-semibold whitespace-nowrap"
                            >
                                #{card.number}
                            </a>
                            <span className="min-w-0 truncate text-sm">{card.name}</span>
                            <span className="flex-1" />
                            <span className="text-xs whitespace-nowrap text-stone-500">{card.list}</span>
                        </li>
                    ))
                )}
            </ul>
        </section>
    );
}
