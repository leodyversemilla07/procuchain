/**
 * Notification Types
 * Contains interfaces for user notifications and notification filtering
 */

// ============================================================================
// NOTIFICATION
// ============================================================================

export interface NotificationData {
    title?: string;
    message?: string;
    pr_number?: string;
    procurement_title?: string;
    stage_identifier?: string;
    current_status?: string;
    timestamp?: string;
    action_type?: string;
    next_stage?: string;
    transition_message?: string;
    document_count?: number;
    corrected_by?: string;
    reason?: string;
    changed_fields?: string[];
    correction_txid?: string | null;
    action?: string;
    actor_name?: string;
    subject_type?: string | null;
    subject_id?: string | null;
    details?: string;
    operation?: string;
    job_id?: string;
    error_message?: string;
    url?: string;
}

export interface Notification {
    id: number;
    type: string;
    data: NotificationData;
    read_at: string | null;
    created_at: string;
    updated_at: string;
}

// ============================================================================
// NOTIFICATION FILTERING
// ============================================================================

export type NotificationFilterType = 'all' | 'read' | 'unread';
