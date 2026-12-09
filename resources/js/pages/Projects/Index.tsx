import { Heading, Text } from '@fluxui-dev/react';
import { CodeBracketIcon, CommandLineIcon, SparklesIcon } from '@fluxui-dev/react/icons';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import List from '../../components/List';
import StartAgentMenu, { type AgentTool } from '../../components/StartAgentMenu';
import AppLayout from '../../layouts/AppLayout';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';

interface Process {
    id: number;
    name: string;
    kind: 'agent' | 'command' | 'terminal';
    title: string | null;
    tasks: { key: string; url: string | null }[];
    pullRequest: { label: string; url: string | null } | null;
}

interface Project {
    id: number;
    name: string;
    repositoryUrl: string | null;
    processes: Process[];
}

interface Workspace {
    id: number;
    name: string;
    projects: Project[];
}

interface Props {
    workspaces: Loaded<Workspace[]>;
    agentTools: AgentTool[];
}

export default function Index({ agentTools, ...props }: Props) {
    const workspaces = readyOr(props.workspaces, []);
    const error = errorOf(props.workspaces);
    const projects = workspaces.flatMap((workspace) => workspace.projects);
    const processes = projects.flatMap((project) => project.processes);
    const agents = processes.filter((process) => process.kind === 'agent').length;
    const commands = processes.length - agents;

    return (
        <>
            <Head title="Projects" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Projects
                </Heading>
                <Text size="sm" className="mt-1 text-xs text-stone-500">
                    {count(projects.length, 'project')} · {count(agents, 'agent')} · {count(commands, 'command')}
                </Text>
            </header>

            {error !== null && (
                <div className="mt-7">
                    <List empty="" error={error}>
                        {[]}
                    </List>
                </div>
            )}

            {workspaces.map((workspace) => {
                // Projects with something running come first, keeping their order otherwise.
                const ordered = [...workspace.projects].sort(
                    (a, b) => Number(b.processes.length > 0) - Number(a.processes.length > 0),
                );
                const running = ordered.filter((project) => project.processes.length > 0).length;

                return (
                    <section key={workspace.id}>
                        <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                            {workspace.name}
                            <span className="ml-1.5 font-normal tracking-normal normal-case">
                                {workspace.projects.length}
                                {running > 0 && ` · ${running} running`}
                            </span>
                        </h2>

                        <List empty="No projects.">
                            {ordered.map((project) => (
                                <ProjectRow key={project.id} project={project} agentTools={agentTools} />
                            ))}
                        </List>
                    </section>
                );
            })}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function ProjectRow({ project, agentTools }: { project: Project; agentTools: AgentTool[] }) {
    const isRunning = project.processes.length > 0;

    return (
        <li
            className={`group/row flex flex-wrap items-center gap-x-2.5 gap-y-1.5 px-3 text-[13px] ${isRunning ? 'pt-[9px] pb-[11px]' : 'py-[5px]'}`}
        >
            <span className={`text-sm ${isRunning ? 'font-semibold text-stone-900' : 'text-stone-500'}`}>
                {project.name}
            </span>
            <span className="flex-1" />
            {project.repositoryUrl && (
                <a
                    href={project.repositoryUrl}
                    target="_blank"
                    rel="noreferrer"
                    title="Open repo on GitHub"
                    aria-label="Open repo on GitHub"
                    className="grid size-[26px] flex-none place-items-center rounded-md text-stone-500 hover:bg-stone-100 hover:text-stone-900"
                >
                    <CodeBracketIcon className="size-3.5" />
                </a>
            )}
            <StartAgentMenu href={`/projects/${project.id}/agents`} agentTools={agentTools} alwaysVisible={isRunning} />

            {isRunning && (
                <ul className="flex basis-full flex-col gap-1">
                    {project.processes.map((process) => (
                        <ProcessLine key={process.id} process={process} />
                    ))}
                </ul>
            )}
        </li>
    );
}

function ProcessLine({ process }: { process: Process }) {
    const isAgent = process.kind === 'agent';
    const Icon = isAgent ? SparklesIcon : CommandLineIcon;

    return (
        <li className="flex min-w-0 items-baseline gap-2 text-[13px] leading-5 text-stone-900" title={process.name}>
            <span className="inline-flex w-[82px] flex-none items-center gap-1 self-center text-xs text-stone-500">
                <Icon className="size-3.5 flex-none" />
                {isAgent ? 'Agent' : 'Command'}
            </span>
            <span className="min-w-0 truncate">{process.title ?? process.name}</span>
            <span className="inline-flex flex-none gap-2 text-xs">
                {process.tasks.map((task) => (
                    <Reference key={task.key} url={task.url}>
                        {task.key}
                    </Reference>
                ))}
                {process.pullRequest && (
                    <Reference url={process.pullRequest.url}>{process.pullRequest.label}</Reference>
                )}
            </span>
        </li>
    );
}

function Reference({ url, children }: { url: string | null; children: ReactNode }) {
    return url ? (
        <a href={url} target="_blank" rel="noreferrer" className="text-stone-500 hover:text-stone-900 hover:underline">
            {children}
        </a>
    ) : (
        <span className="text-stone-500">{children}</span>
    );
}

function count(amount: number, noun: string): string {
    return `${amount} ${noun}${amount === 1 ? '' : 's'}`;
}
