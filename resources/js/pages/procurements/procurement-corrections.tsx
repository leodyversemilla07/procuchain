import { ProcurementCorrectionsTab } from '@/components/show-procurement/corrections-tab';
import { DocumentCorrectionSheet } from '@/components/documents/document-correction-sheet';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Button } from '@/components/ui/button';
import BacSecretariatLayout from '@/layouts/bac-secretariat-layout';
import { Head, Link } from '@inertiajs/react';
import { ArrowLeft, FileText } from 'lucide-react';
import { useState } from 'react';

interface ProcurementCorrectionPageProps {
    procurement: {
        pr_number: string;
        title: string;
        description: string | null;
        abc_amount: string;
        funding_source: string | null;
        category: string;
        procurement_mode: string;
        office: string | null;
        end_user: string | null;
        bac_resolution_number: string | null;
        bac_resolution_date: string | null;
        philgeps_reference: string | null;
        philgeps_posting_date: string | null;
        approved_by: string | null;
        approval_date: string | null;
        has_corrections: boolean;
        latest_correction: {
            timestamp: string;
            corrected_by: string;
            reason: string;
            changed_fields: string[];
        } | null;
    };
    corrections: {
        pr_number: string;
        timestamp: string;
        reason: string;
        corrected_by: string;
        correction_type: string;
        correction_type_display: string;
        changed_fields: string[];
        metadata: Record<string, unknown>;
    }[];
    documents: {
        id: number;
        pr_number: string;
        file_name: string;
        file_size: number;
        hash: string;
        document_type: string;
        stage: string;
        blockchain_txid: string | null;
        blockchain_write_status: string;
    }[];
}

export default function ProcurementCorrections({
    procurement,
    corrections,
    documents,
}: ProcurementCorrectionPageProps) {
    const [selectedDocument, setSelectedDocument] = useState<
        ProcurementCorrectionPageProps['documents'][number] | null
    >(null);
    return (
        <BacSecretariatLayout>
            <Head title={`Corrections · ${procurement.pr_number}`} />
            <div className="flex flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <Button
                    nativeButton={false}
                    variant="ghost"
                    className="mb-4 -ml-3"
                    render={
                        <Link
                            href={`/bac-secretariat/procurements-list/${encodeURIComponent(procurement.pr_number)}`}
                        />
                    }
                >
                    <ArrowLeft /> Back to procurement
                </Button>
                <div className="mb-6">
                    <p className="text-muted-foreground text-sm">{procurement.pr_number}</p>
                    <h1 className="mt-1 text-3xl font-semibold tracking-tight">Procurement corrections</h1>
                    <p className="text-muted-foreground mt-2">
                        Review and correct procurement metadata recorded on MultiChain.
                    </p>
                </div>
                <ProcurementCorrectionsTab
                    prNumber={procurement.pr_number}
                    hasCorrections={procurement.has_corrections}
                    latestCorrection={procurement.latest_correction ?? undefined}
                    corrections={corrections}
                    procurement={{
                        title: procurement.title,
                        description: procurement.description ?? '',
                        abc_amount: Number(procurement.abc_amount),
                        formatted_abc_amount: Number(procurement.abc_amount).toLocaleString('en-PH', {
                            minimumFractionDigits: 2,
                        }),
                        funding_source: procurement.funding_source ?? '',
                        category: procurement.category,
                        procurement_mode: procurement.procurement_mode,
                        office: procurement.office ?? '',
                        end_user: procurement.end_user ?? '',
                        bac_resolution_number: procurement.bac_resolution_number ?? '',
                        bac_resolution_date: procurement.bac_resolution_date ?? '',
                        philgeps_reference: procurement.philgeps_reference ?? '',
                        philgeps_posting_date: procurement.philgeps_posting_date ?? '',
                        approved_by: procurement.approved_by ?? '',
                        approval_date: procurement.approval_date ?? '',
                    }}
                />
                <Card className="mt-8">
                    <CardHeader>
                        <CardTitle>Document corrections</CardTitle>
                        <CardDescription>
                            Replace or invalidate a published procurement document while preserving its audit trail.
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {documents.length === 0 ? (
                            <p className="text-muted-foreground text-sm">
                                No documents have been uploaded for this procurement.
                            </p>
                        ) : (
                            documents.map((document) => (
                                <div
                                    key={document.id}
                                    className="flex flex-col gap-3 rounded-lg border p-4 sm:flex-row sm:items-center sm:justify-between"
                                >
                                    <div className="flex min-w-0 items-start gap-3">
                                        <FileText className="text-muted-foreground mt-0.5 size-4 shrink-0" />
                                        <div className="min-w-0">
                                            <p className="truncate font-medium">{document.file_name}</p>
                                            <p className="text-muted-foreground text-sm">
                                                {document.document_type.replaceAll('_', ' ')} ·{' '}
                                                {document.stage.replaceAll('_', ' ')} ·{' '}
                                                {(document.file_size / 1024 / 1024).toFixed(2)} MB
                                            </p>
                                            <p className="text-muted-foreground font-mono text-xs">
                                                {document.blockchain_write_status === 'done'
                                                    ? `${document.hash.slice(0, 18)}…`
                                                    : 'Waiting for blockchain publication'}
                                            </p>
                                        </div>
                                    </div>
                                    <Button
                                        variant="outline"
                                        disabled={
                                            !document.blockchain_txid || document.blockchain_write_status !== 'done'
                                        }
                                        onClick={() => setSelectedDocument(document)}
                                    >
                                        Correct document
                                    </Button>
                                </div>
                            ))
                        )}
                    </CardContent>
                </Card>
                {selectedDocument && selectedDocument.blockchain_txid && (
                    <DocumentCorrectionSheet
                        open={selectedDocument !== null}
                        onOpenChange={(open) => {
                            if (!open) setSelectedDocument(null);
                        }}
                        documentId={selectedDocument.id}
                        pr_number={selectedDocument.pr_number}
                        procurementTitle={procurement.title}
                        originalDocumentHash={selectedDocument.hash}
                        originalTxid={selectedDocument.blockchain_txid}
                    />
                )}
            </div>
        </BacSecretariatLayout>
    );
}
