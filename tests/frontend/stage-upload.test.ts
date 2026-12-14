import type { WorkflowStage } from '@/types/workflow';
import { describe, expect, it } from 'vite-plus/test';
import { getNextStageLink } from '@/lib/stage-upload';

const initiation: WorkflowStage = {
    value: 'procurement_initiation',
    display_name: 'Procurement Initiation',
    is_optional: false,
    is_current: false,
    is_completed: true,
};
const preparation: WorkflowStage = {
    value: 'pre_procurement_conference',
    display_name: 'Pre-Procurement Conference',
    is_optional: false,
    is_current: true,
    is_completed: false,
    url: '/bac-secretariat/pre-procurement/PR-2026-001-0201/pre_procurement_conference',
};

describe('getNextStageLink', () => {
    it('links to the next active stage using its workflow URL', () => {
        expect(getNextStageLink(initiation.value, [initiation, preparation])).toEqual({
            name: preparation.display_name,
            url: preparation.url,
        });
    });

    it('links to the immediate successor when revisiting a completed stage', () => {
        const completedPreparation = { ...preparation, is_current: false, is_completed: true };
        expect(getNextStageLink(initiation.value, [initiation, completedPreparation])?.url).toBe(preparation.url);
    });

    it('does not link from an incomplete stage or to a locked stage', () => {
        expect(
            getNextStageLink(initiation.value, [{ ...initiation, is_completed: false }, preparation]),
        ).toBeUndefined();
        expect(getNextStageLink(initiation.value, [initiation, { ...preparation, is_current: false }])).toBeUndefined();
    });

    it('does not link from an unknown or final stage, or to a stage without a URL', () => {
        expect(getNextStageLink('unknown', [initiation, preparation])).toBeUndefined();
        expect(getNextStageLink(initiation.value, [initiation])).toBeUndefined();
        expect(getNextStageLink(initiation.value, [initiation, { ...preparation, url: undefined }])).toBeUndefined();
    });
});
