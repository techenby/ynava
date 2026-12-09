import { Button, Dropdown } from '@fluxui-dev/react';
import { ChevronDownIcon } from '@fluxui-dev/react/icons';

export interface AgentTool {
    id: number;
    name: string;
}

interface Props {
    href: string;
    agentTools: AgentTool[];
    data?: Record<string, string>;
}

/** Shows while its row, marked `group/row`, is hovered, holds focus, or has the menu open. */
export default function StartAgentMenu({ href, agentTools, data = {} }: Props) {
    if (agentTools.length === 0) {
        return null;
    }

    return (
        <span className="flex-none opacity-0 group-hover/row:opacity-100 focus-within:opacity-100 has-[[aria-expanded=true]]:opacity-100">
            <Dropdown align="end">
                <Dropdown.Trigger>
                    <Button size="xs" variant="outline" iconTrailing={ChevronDownIcon}>
                        Start agent
                    </Button>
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
