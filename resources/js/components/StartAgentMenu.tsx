import { Dropdown } from '@fluxui-dev/react';
import { ChevronDownIcon } from '@fluxui-dev/react/icons';

export interface AgentTool {
    id: number;
    name: string;
}

interface Props {
    href: string;
    agentTools: AgentTool[];
    data?: Record<string, string>;
    /** Shown all the time rather than only while its row, marked `group/row`, is hovered. */
    alwaysVisible?: boolean;
}

/** A quiet outline button whose menu starts one of Solo's agents. Shows while its row is hovered, holds focus, or has the menu open. */
export default function StartAgentMenu({ href, agentTools, data = {}, alwaysVisible = false }: Props) {
    if (agentTools.length === 0) {
        return null;
    }

    return (
        <span
            className={`flex-none ${alwaysVisible ? '' : 'opacity-0 group-hover/row:opacity-100 focus-within:opacity-100 has-[[aria-expanded=true]]:opacity-100'}`}
        >
            <Dropdown align="end">
                <Dropdown.Trigger>
                    <button
                        type="button"
                        className="inline-flex h-[26px] cursor-pointer items-center gap-1 rounded-md border border-stone-200 pr-1.5 pl-2.5 text-xs whitespace-nowrap text-stone-500 hover:bg-stone-100 hover:text-stone-900 focus-visible:outline-2 focus-visible:-outline-offset-1 focus-visible:outline-[#f53003] aria-expanded:bg-stone-100 aria-expanded:text-stone-900"
                    >
                        Start agent
                        <ChevronDownIcon className="size-3.5" />
                    </button>
                </Dropdown.Trigger>
                <Dropdown.Menu>
                    {agentTools.map((tool) => (
                        <Dropdown.Item
                            key={tool.id}
                            href={href}
                            method="post"
                            data={{ ...data, agent_tool_id: tool.id }}
                            preserveScroll
                        >
                            {tool.name}
                        </Dropdown.Item>
                    ))}
                </Dropdown.Menu>
            </Dropdown>
        </span>
    );
}
