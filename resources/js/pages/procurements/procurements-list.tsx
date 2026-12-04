import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { PreBidConferenceDialog } from '@/components/pre-bid-conference-dialog';
import { PreProcurementDialog } from '@/components/pre-procurement-conference-dialog';
import { SupplementalBidBulletinDialog } from '@/components/supplemental-bid-bulletin-dialog';
import BacSecretariatLayout from '@/layouts/bac-secretariat-layout';
import { Head, Link, router } from '@inertiajs/react';
import { FileText, Plus } from 'lucide-react';
import { useState } from 'react';

type DecisionType = 'pre-procurement' | 'pre-bid' | 'supplemental-bid-bulletin';

interface ProcurementListItem {
    id: string;
    pr_number: string;
    title: string;
    category: string;
    procurement_mode: string;
    abc_amount: string;
    current_status: string | null;
    current_stage: string | null;
    blockchain_write_status: string;
    blockchain_write_error: string | null;
    documents_count: number;
    initiated_at: string | null;
    is_archived: boolean;
}

export default function ProcurementsList({
    procurements,
    total,
    isArchived,
    error,
}: {
    procurements: ProcurementListItem[];
    total: number;
    isArchived: boolean;
    error?: string;
}) {
    const [activeDecision, setActiveDecision] = useState<DecisionType | null>(null);
    const [selectedProcurement, setSelectedProcurement] = useState<ProcurementListItem | null>(null);

    function openDecision(procurement: ProcurementListItem, decision: DecisionType) {
        setSelectedProcurement(procurement);
        setActiveDecision(decision);
    }

    function reloadProcurements() {
        setActiveDecision(null);
        setSelectedProcurement(null);
        router.reload({ only: ['procurements'] });
    }

    return (
        <BacSecretariatLayout breadcrumbs={[{ title: 'Procurements', href: '/bac-secretariat/procurements-list' }]}>
            <Head title="Procurements" />
            <div className="flex flex-1 flex-col gap-4 p-4 sm:gap-6 sm:p-6">
                <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
                    <div>
                        <p className="text-muted-foreground text-sm">BAC Secretariat</p>
                        <h1 className="text-3xl font-semibold tracking-tight">
                            {isArchived ? 'Archived procurements' : 'Procurements'}
                        </h1>
                        <p className="text-muted-foreground mt-1 text-sm">
                            Your procurement requests and their blockchain publication status.
                        </p>
                    </div>
                    <div className="flex flex-wrap gap-2">
                        <Button
                            variant={isArchived ? 'outline' : 'default'}
                            onClick={() => router.get('/bac-secretariat/procurements-list')}
                        >
                            Active
                        </Button>
                        <Button
                            variant={isArchived ? 'default' : 'outline'}
                            onClick={() => router.get('/bac-secretariat/procurements-list', { archived: '1' })}
                        >
                            Archived
                        </Button>
                        {!isArchived && (
                            <Button
                                nativeButton={false}
                                render={<Link href="/bac-secretariat/procurement-initiation" />}
                            >
                                <Plus /> Initiate procurement
                            </Button>
                        )}
                    </div>
                </div>

                {error && (
                    <p role="alert" className="text-destructive mb-4">
                        {error}
                    </p>
                )}
                <Card>
                    <CardHeader>
                        <CardTitle>{isArchived ? 'Archived procurements' : 'My procurements'}</CardTitle>
                        <CardDescription>
                            {total} request{total === 1 ? '' : 's'}
                        </CardDescription>
                    </CardHeader>
                    <CardContent className="space-y-3">
                        {procurements.length === 0 ? (
                            <div className="text-muted-foreground flex flex-col items-center gap-3 py-12 text-center">
                                <FileText className="size-8" />
                                <p>No procurements yet. Start with an initiation request.</p>
                            </div>
                        ) : (
                            procurements.map((procurement) => (
                                <article
                                    key={procurement.pr_number}
                                    className="flex flex-wrap items-center gap-4 rounded-lg border p-4"
                                >
                                    <Link
                                        href={`/bac-secretariat/procurements-list/${encodeURIComponent(procurement.pr_number)}`}
                                        className="min-w-0 flex-1"
                                    >
                                        <p className="text-muted-foreground text-xs font-medium">
                                            {procurement.pr_number}
                                        </p>
                                        <h2 className="mt-1 font-medium">{procurement.title}</h2>
                                        <p className="text-muted-foreground mt-1 text-sm">
                                            {procurement.category.replaceAll('_', ' ')} ·{' '}
                                            {procurement.procurement_mode.replaceAll('_', ' ')}
                                        </p>
                                    </Link>
                                    <span className="text-sm font-medium">
                                        ₱
                                        {Number(procurement.abc_amount).toLocaleString('en-PH', {
                                            minimumFractionDigits: 2,
                                        })}
                                    </span>
                                    <Badge
                                        variant={
                                            procurement.blockchain_write_status === 'done'
                                                ? 'default'
                                                : procurement.blockchain_write_status === 'failed'
                                                  ? 'destructive'
                                                  : 'outline'
                                        }
                                    >
                                        {procurement.blockchain_write_status === 'done'
                                            ? procurement.current_status?.replaceAll('_', ' ')
                                            : procurement.blockchain_write_status === 'failed'
                                              ? 'Publish failed'
                                              : 'Publishing'}
                                    </Badge>
                                    {procurement.blockchain_write_error && (
                                        <p className="text-destructive basis-full text-sm">
                                            {procurement.blockchain_write_error}
                                        </p>
                                    )}
                                    {decisionFor(procurement) && (
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            disabled={procurement.blockchain_write_status === 'pending'}
                                            onClick={() => openDecision(procurement, decisionFor(procurement)!.type)}
                                        >
                                            {decisionFor(procurement)!.label}
                                        </Button>
                                    )}
                                    {!isArchived && procurement.current_stage === 'completed' && (
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            onClick={() => {
                                                router.post(
                                                    `/bac-secretariat/procurement/${encodeURIComponent(procurement.pr_number)}/archive`,
                                                    { reason: 'Archived from procurement list' },
                                                    { preserveScroll: true, onSuccess: reloadProcurements },
                                                );
                                            }}
                                        >
                                            Archive
                                        </Button>
                                    )}
                                    {isArchived && (
                                        <Button
                                            variant="outline"
                                            size="sm"
                                            onClick={() => {
                                                router.delete(
                                                    `/bac-secretariat/procurement/${encodeURIComponent(procurement.pr_number)}/archive`,
                                                    { preserveScroll: true, onSuccess: reloadProcurements },
                                                );
                                            }}
                                        >
                                            Restore
                                        </Button>
                                    )}
                                </article>
                            ))
                        )}
                    </CardContent>
                </Card>
                {selectedProcurement && (
                    <>
                        <PreProcurementDialog
                            open={activeDecision === 'pre-procurement'}
                            onOpenChange={(open) => !open && setActiveDecision(null)}
                            pr_number={selectedProcurement.pr_number}
                            procurementTitle={selectedProcurement.title}
                            onComplete={reloadProcurements}
                        />
                        <PreBidConferenceDialog
                            open={activeDecision === 'pre-bid'}
                            onOpenChange={(open) => !open && setActiveDecision(null)}
                            pr_number={selectedProcurement.pr_number}
                            procurementTitle={selectedProcurement.title}
                            onComplete={reloadProcurements}
                        />
                        <SupplementalBidBulletinDialog
                            open={activeDecision === 'supplemental-bid-bulletin'}
                            onOpenChange={(open) => !open && setActiveDecision(null)}
                            pr_number={selectedProcurement.pr_number}
                            procurementTitle={selectedProcurement.title}
                            onComplete={reloadProcurements}
                        />
                    </>
                )}
            </div>
        </BacSecretariatLayout>
    );
}

function decisionFor(procurement: ProcurementListItem): { type: DecisionType; label: string } | null {
    if (procurement.blockchain_write_status !== 'done') return null;

    if (
        procurement.current_stage === 'pre_procurement_conference' &&
        procurement.current_status === 'procurement_submitted'
    ) {
        return { type: 'pre-procurement', label: 'Record pre-procurement decision' };
    }
    if (
        procurement.current_stage === 'pre_bid_conference' &&
        procurement.current_status === 'bidding_documents_published'
    ) {
        return { type: 'pre-bid', label: 'Record pre-bid decision' };
    }
    if (
        procurement.current_stage === 'supplemental_bid_bulletin' &&
        procurement.current_status === 'pre_bid_conference_completed'
    ) {
        return { type: 'supplemental-bid-bulletin', label: 'Record bulletin decision' };
    }

    return null;
}
