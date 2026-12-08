import type { DocumentGuide } from '@/types/document-guide';
import type { WorkflowStage } from '@/types/workflow';

export function getNextStageLink(stageValue: string, stages: readonly WorkflowStage[] = []) {
    const index = stages.findIndex((stage) => stage.value === stageValue);
    if (index === -1 || !stages[index].is_completed) {
        return undefined;
    }

    const next = stages[index + 1];
    if (next?.url && (next.is_current || next.is_completed)) {
        return { name: next.display_name, url: next.url };
    }
}

export function getUploadedRequiredCount(documentGuide: DocumentGuide | undefined, uploadedDocuments: string[]): number {
    if (!documentGuide) {
        return 0;
    }

    const uploaded = Array.isArray(uploadedDocuments) ? uploadedDocuments : [];
    return documentGuide.required_documents.filter((document) => uploaded.includes(document.value)).length;
}

export function getUploadedOptionalCount(documentGuide: DocumentGuide | undefined, uploadedDocuments: string[]): number {
    if (!documentGuide) {
        return 0;
    }

    const uploaded = Array.isArray(uploadedDocuments) ? uploadedDocuments : [];
    return documentGuide.optional_documents.filter((document) => uploaded.includes(document.value)).length;
}

export function getStageCompletionPercentage(documentGuide: DocumentGuide | undefined, uploadedRequiredCount: number): number {
    if (!documentGuide || documentGuide.counts.required_count === 0) {
        return 100;
    }

    return Math.round((uploadedRequiredCount / documentGuide.counts.required_count) * 100);
}

export function hasUploadedAllRequiredDocuments(documentGuide: DocumentGuide | undefined, uploadedRequiredCount: number): boolean {
    if (!documentGuide) {
        return false;
    }

    return uploadedRequiredCount === documentGuide.counts.required_count;
}
