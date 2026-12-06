import { router } from '@inertiajs/react';

export const formatStageName = (stage: string | undefined): string => {
    if (!stage) return '';
    return stage
        .split('_')
        .map((word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
        .join(' ');
};

export const formatUserName = (user: string | undefined): string => {
    if (!user || user === 'Unknown' || user === 'System' || user.trim() === '') return 'System Process';
    return user;
};

export interface DashboardStats {
    ongoingProjects: number;
    pendingActions?: number;
    completedBiddings: number;
    totalDocuments: number;
}

export interface RecentActivity {
    id: string;
    title: string;
    action: string;
    date: string;
    user: string;
    stage?: string;
}

export interface RecentProcurement {
    id: string;
    title: string;
    stage: string;
    status: string;
}

export function buildErrorState(error: string | undefined, title: string) {
    if (!error) {
        return undefined;
    }

    return {
        title,
        description: error,
        tone: 'destructive' as const,
        retryLabel: 'Retry',
        onRetry: () => router.reload(),
    };
}

export function deduplicateProcurements(
    procurements: Array<{ id?: string | number; title: string; stage: string; status: string } | null | undefined>,
): RecentProcurement[] {
    const seen = new Set<string>();
    return procurements
        .filter((procurement) => {
            if (!procurement || procurement.id === undefined || procurement.id === null) {
                return false;
            }

            const id = String(procurement.id);
            if (seen.has(id)) {
                return false;
            }

            seen.add(id);

            return true;
        })
        .map((procurement) => ({
            id: String(procurement!.id),
            title: procurement!.title,
            stage: procurement!.stage,
            status: procurement!.status,
        }));
}
