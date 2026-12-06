import { resolveStageActionPhase } from '@/lib/stage-action-map';
import { useMemo } from 'react';

type StagePhase = 'pre_procurement' | 'procurement' | 'post_procurement' | string;

export interface StageActionParams {
    pr_number: string;
    stage?: string;
}

export interface StageAction {
    url: string;
}

export interface StageActions {
    upload: (params: StageActionParams) => StageAction;
    complete: (params: StageActionParams) => StageAction;
    skip: (params: StageActionParams) => StageAction;
    repeat: (params: StageActionParams) => StageAction;
    deliveryDetails: (params: { pr_number: string }) => StageAction;
}

const PHASE_SLUGS: Record<string, string> = {
    pre_procurement: 'pre-procurement',
    procurement: 'procurement',
    post_procurement: 'post-procurement',
};

/**
 * The stage endpoints of the procurement stage controller.
 *
 * The routes are resolved from the phase of the stage so that the same
 * actions work for every procurement mode.
 */
export function resolveStageActions(stageValue?: string, phase?: StagePhase): StageActions {
    const resolvedPhase = resolveStageActionPhase(stageValue, phase);
    const slug = PHASE_SLUGS[resolvedPhase] ?? 'procurement';

    const stageAction = (params: StageActionParams, action: string): StageAction => ({
        url: `/bac-secretariat/${slug}/${encodeURIComponent(params.pr_number)}/${encodeURIComponent(params.stage ?? stageValue ?? '')}/${action}`,
    });

    return {
        upload: (params) => stageAction(params, 'upload-document'),
        complete: (params) => stageAction(params, 'complete'),
        skip: (params) => stageAction(params, 'skip'),
        repeat: (params) => ({
            url: `/bac-secretariat/procurement/${encodeURIComponent(params.pr_number)}/${encodeURIComponent(params.stage ?? stageValue ?? '')}/repeat`,
        }),
        deliveryDetails: (params) => ({
            url: `/bac-secretariat/post-procurement/${encodeURIComponent(params.pr_number)}/delivery-details`,
        }),
    };
}

export function useStageActions(stageValue?: string, phase?: StagePhase): StageActions {
    return useMemo(() => resolveStageActions(stageValue, phase), [phase, stageValue]);
}
