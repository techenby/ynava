import {
    GitMergeIcon,
    GitPullRequestClosedIcon,
    GitPullRequestDraftIcon,
    GitPullRequestIcon,
} from '@/components/icons';
import type { PullRequestRow } from '@/types';

export default function PullRequestIcon({ state }: { state: PullRequestRow['state'] }) {
    switch (state) {
        case 'merged':
            return <GitMergeIcon />;
        case 'closed':
            return <GitPullRequestClosedIcon />;
        case 'draft':
            return <GitPullRequestDraftIcon />;
        default:
            return <GitPullRequestIcon />;
    }
}
