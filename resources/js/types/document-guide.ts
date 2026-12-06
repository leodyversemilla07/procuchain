export interface DocumentItem {
    value: string;
    display_name: string;
    description: string;
}

export interface DocumentGuide {
    stage: string;
    stage_display_name: string;
    phase: string;
    phase_key: string;
    description: string | null;
    is_optional: boolean;
    is_repeatable: boolean;
    mode: string;
    mode_display_name: string;
    ngpa_reference: string | null;
    is_alternative_mode: boolean;
    required_documents: DocumentItem[];
    optional_documents: DocumentItem[];
    counts: {
        required_count: number;
        optional_count: number;
        total_count: number;
    };
}

export interface UploadedDocument {
    id: number;
    document_type: string;
    filename: string;
    description: string | null;
    uploaded_at: string;
    blockchain_write_status: string;
    blockchain_write_error: string | null;
    txid: string | null;
}
