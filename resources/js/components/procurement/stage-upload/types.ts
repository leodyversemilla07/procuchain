import type { WorkflowInfo } from '@/types';

export interface StageUploadProcurement {
    pr_number: string;
    title: string;
    status?: string;
    stage_value?: string;
    current_stage?: string | null;
    delivery_location?: string | null;
    delivery_date?: string | null;
    delivery_term_days?: number | null;
}

export interface StageUploadWorkflowProps {
    procurement: StageUploadProcurement;
    workflowInfo?: WorkflowInfo;
}

export interface ConfirmDialogState {
    open: boolean;
    documentValue: string;
    documentName: string;
}
