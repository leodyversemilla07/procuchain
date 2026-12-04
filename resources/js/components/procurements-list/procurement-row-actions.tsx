import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Button } from '@/components/ui/button';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import type { ProcurementListItem } from '@/types';
import {
    procurementArchiveUrl,
    procurementShowUrl,
    procurementVerificationUrl,
} from '@/utils/procurement-urls';
import { router } from '@inertiajs/react';
import { Copy, Eye, MoreHorizontal, MoreVertical, ShieldCheck, UploadCloud } from 'lucide-react';
import { useState } from 'react';
import { toast } from 'sonner';

export type ProcurementDecisionType = 'pre-procurement' | 'pre-bid' | 'supplemental-bid-bulletin';

export function procurementDecisionFor(
    procurement: ProcurementListItem,
): { type: ProcurementDecisionType; label: string } | null {
    if (procurement.blockchain_write_status !== 'done') return null;

    if (procurement.stage === 'pre_procurement_conference' && procurement.current_status === 'procurement_submitted') {
        return { type: 'pre-procurement', label: 'Record pre-procurement decision' };
    }
    if (procurement.stage === 'pre_bid_conference' && procurement.current_status === 'bidding_documents_published') {
        return { type: 'pre-bid', label: 'Record pre-bid decision' };
    }
    if (
        procurement.stage === 'supplemental_bid_bulletin' &&
        procurement.current_status === 'pre_bid_conference_completed'
    ) {
        return { type: 'supplemental-bid-bulletin', label: 'Record bulletin decision' };
    }

    return null;
}

interface ProcurementRowActionsProps {
    procurement: ProcurementListItem;
    userRole: string;
    isArchived?: boolean;
    orientation?: 'horizontal' | 'vertical';
    onOpenPreProcurementDialog?: (procurement: ProcurementListItem) => void;
    onOpenPreBidDialog?: (procurement: ProcurementListItem) => void;
    onOpenSupplementalBidBulletinDialog?: (procurement: ProcurementListItem) => void;
}

export function ProcurementRowActions({
    procurement,
    userRole,
    isArchived = false,
    orientation = 'horizontal',
    onOpenPreProcurementDialog,
    onOpenPreBidDialog,
    onOpenSupplementalBidBulletinDialog,
}: ProcurementRowActionsProps) {
    const [showArchiveDialog, setShowArchiveDialog] = useState(false);
    const [showRestoreDialog, setShowRestoreDialog] = useState(false);
    const decision = procurementDecisionFor(procurement);
    const workflowActions = procurement.workflow_actions ?? [];
    const canManage = userRole === 'bac_secretariat';
    const canArchive = userRole === 'bac_secretariat' || userRole === 'admin';

    const openDecision = () => {
        if (decision?.type === 'pre-procurement') onOpenPreProcurementDialog?.(procurement);
        if (decision?.type === 'pre-bid') onOpenPreBidDialog?.(procurement);
        if (decision?.type === 'supplemental-bid-bulletin') onOpenSupplementalBidBulletinDialog?.(procurement);
    };

    return (
        <>
            <DropdownMenu>
                <DropdownMenuTrigger
                    render={
                        <Button
                            variant="ghost"
                            size="icon"
                            aria-label={`Open actions for ${procurement.id}`}
                        />
                    }
                >
                    {orientation === 'vertical' ? <MoreVertical /> : <MoreHorizontal />}
                </DropdownMenuTrigger>
                <DropdownMenuContent align="end" className="w-60">
                    <DropdownMenuGroup>
                        <DropdownMenuLabel>Actions</DropdownMenuLabel>
                        <DropdownMenuItem
                            onClick={async () => {
                                try {
                                    await navigator.clipboard.writeText(procurement.id);
                                    toast.success('Procurement ID copied');
                                } catch {
                                    toast.error('Failed to copy ID');
                                }
                            }}
                        >
                            <Copy />
                            Copy procurement ID
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            onClick={() => router.visit(procurementShowUrl(userRole, procurement.id))}
                        >
                            <Eye />
                            View details
                        </DropdownMenuItem>
                        <DropdownMenuItem
                            onClick={() => router.visit(procurementVerificationUrl(procurement.id))}
                        >
                            <ShieldCheck />
                            Verify integrity
                        </DropdownMenuItem>
                        {workflowActions.map((action) =>
                            action.href ? (
                                <DropdownMenuItem
                                    key={`${action.type}-${action.label}`}
                                    onClick={() => router.visit(action.href!)}
                                >
                                    <UploadCloud />
                                    {action.label}
                                </DropdownMenuItem>
                            ) : null,
                        )}
                        {decision && canManage && (
                            <DropdownMenuItem onClick={openDecision}>
                                <UploadCloud />
                                {decision.label}
                            </DropdownMenuItem>
                        )}
                    </DropdownMenuGroup>
                    {canArchive && (isArchived || procurement.stage === 'completed') && (
                        <>
                            <DropdownMenuSeparator />
                            <DropdownMenuGroup>
                                {isArchived ? (
                                    <DropdownMenuItem onClick={() => setShowRestoreDialog(true)}>
                                        Restore procurement
                                    </DropdownMenuItem>
                                ) : (
                                    <DropdownMenuItem
                                        variant="destructive"
                                        onClick={() => setShowArchiveDialog(true)}
                                    >
                                        Archive procurement
                                    </DropdownMenuItem>
                                )}
                            </DropdownMenuGroup>
                        </>
                    )}
                </DropdownMenuContent>
            </DropdownMenu>

            <AlertDialog open={showArchiveDialog} onOpenChange={setShowArchiveDialog}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Archive procurement?</AlertDialogTitle>
                        <AlertDialogDescription>
                            This will move <strong>{procurement.title}</strong> to the archived list. It stays on the
                            blockchain.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            className="bg-destructive hover:bg-destructive/90"
                            onClick={() => {
                                router.post(
                                    procurementArchiveUrl(procurement.id),
                                    { reason: 'User archived from list' },
                                    {
                                        preserveScroll: true,
                                        onSuccess: () => {
                                            toast.success('Procurement archived');
                                            setShowArchiveDialog(false);
                                        },
                                        onError: () => toast.error('Failed to archive procurement'),
                                    },
                                );
                            }}
                        >
                            Archive
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>

            <AlertDialog open={showRestoreDialog} onOpenChange={setShowRestoreDialog}>
                <AlertDialogContent>
                    <AlertDialogHeader>
                        <AlertDialogTitle>Restore procurement?</AlertDialogTitle>
                        <AlertDialogDescription>
                            This will move <strong>{procurement.title}</strong> back to the active list.
                        </AlertDialogDescription>
                    </AlertDialogHeader>
                    <AlertDialogFooter>
                        <AlertDialogCancel>Cancel</AlertDialogCancel>
                        <AlertDialogAction
                            onClick={() => {
                                router.delete(procurementArchiveUrl(procurement.id), {
                                    preserveScroll: true,
                                    onSuccess: () => {
                                        toast.success('Procurement restored');
                                        setShowRestoreDialog(false);
                                    },
                                    onError: () => toast.error('Failed to restore procurement'),
                                });
                            }}
                        >
                            Restore
                        </AlertDialogAction>
                    </AlertDialogFooter>
                </AlertDialogContent>
            </AlertDialog>
        </>
    );
}
