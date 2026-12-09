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

export default function StartAgentMenu({ href, agentTools, data = {} }: Props) {
    return (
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
    );
}
