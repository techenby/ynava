import { Heading, Text } from '@fluxui-dev/react';
import { Head } from '@inertiajs/react';
import type { ReactNode } from 'react';

import StartAgentMenu, { type AgentTool } from '../../components/StartAgentMenu';
import List from '../../components/List';
import AppLayout from '../../layouts/AppLayout';
import { type Loaded, errorOf, readyOr } from '../../lib/loaded';

interface Process {
    id: number;
    name: string;
    kind: 'agent' | 'command' | 'terminal';
}

interface Project {
    id: number;
    name: string;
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
    const agents = projects.flatMap((project) => project.processes).filter((process) => process.kind === 'agent');

    return (
        <>
            <Head title="Projects" />

            <header>
                <Heading level={1} className="text-[22px] font-bold text-stone-900">
                    Projects
                </Heading>
                <Text size="sm" className="mt-1 text-stone-500">
                    {count(projects.length, 'project')} · {count(agents.length, 'agent')} running
                </Text>
            </header>

            {error !== null && (
                <div className="mt-7">
                    <List empty="" error={error}>
                        {[]}
                    </List>
                </div>
            )}

            {workspaces.map((workspace) => (
                <section key={workspace.id}>
                    <h2 className="mt-7 mb-2.5 text-[13px] font-bold tracking-[0.05em] text-stone-500 uppercase">
                        {workspace.name}
                        <span className="ml-1.5 font-normal tracking-normal">{workspace.projects.length}</span>
                    </h2>

                    <List empty="No projects.">
                        {workspace.projects.map((project) => (
                            <ProjectRow key={project.id} project={project} agentTools={agentTools} />
                        ))}
                    </List>
                </section>
            ))}
        </>
    );
}

Index.layout = (page: ReactNode) => <AppLayout>{page}</AppLayout>;

function ProjectRow({ project, agentTools }: { project: Project; agentTools: AgentTool[] }) {
    const running = project.processes.map((process) => process.name).join(' · ');

    return (
        <li className="group/row flex items-center gap-2.5 px-3 py-[9px] text-[13px]">
            <span className="text-sm font-semibold">{project.name}</span>
            <span className="min-w-0 truncate text-xs text-stone-500">{running && `Running ${running}`}</span>
            <span className="flex-1" />
            <StartAgentMenu href={`/projects/${project.id}/agents`} agentTools={agentTools} />
        </li>
    );
}

function count(amount: number, noun: string): string {
    return `${amount} ${noun}${amount === 1 ? '' : 's'}`;
}
