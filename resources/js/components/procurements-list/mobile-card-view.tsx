import { ProcurementRowActions } from '@/components/procurements-list/procurement-row-actions';
import { TruncateBadge } from '@/components/truncate-badge';
import { Card, CardContent } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import { getStageBadgeStyle, getStatusBadgeStyle } from '@/constants/procurement-badges';
import { cn } from '@/lib/utils';
import type { Stage, Status } from '@/types';
import { ProcurementListItem } from '@/types';
import { procurementShowUrl } from '@/utils/procurement-urls';
import { Link } from '@inertiajs/react';
import { CalendarIcon, FileIcon } from 'lucide-react';

interface MobileCardViewProps {
    procurement: ProcurementListItem;
    selected: boolean;
    onSelect: (checked: boolean) => void;
    onOpenPreProcurementDialog?: (procurement: ProcurementListItem) => void;
    onOpenPreBidDialog?: (procurement: ProcurementListItem) => void;
    onOpenSupplementalBidBulletinDialog?: (procurement: ProcurementListItem) => void;
    userRole: string;
}

const formatLabel = (value: string): string => {
    return value
        .split('_')
        .map((word) => word.charAt(0).toUpperCase() + word.slice(1).toLowerCase())
        .join(' ');
};

const formatDate = (date: string): string => {
    const formattedDate = new Date(date);
    return !isNaN(formattedDate.getTime())
        ? formattedDate.toLocaleDateString('en-US', {
              month: 'short',
              day: 'numeric',
              year: 'numeric',
          })
        : date;
};

export const MobileCardView = ({
    procurement,
    selected,
    onSelect,
    onOpenPreProcurementDialog,
    onOpenPreBidDialog,
    onOpenSupplementalBidBulletinDialog,
    userRole,
}: MobileCardViewProps) => {
    return (
        <Card className={cn('transition-all duration-200', selected && 'ring-primary bg-muted/50 ring-2')}>
            <CardContent className="p-4">
                <div className="flex items-start gap-3">
                    <div className="pt-1">
                        <Checkbox
                            checked={selected}
                            onCheckedChange={onSelect}
                            aria-label={`Select procurement ${procurement.id}`}
                            className="data-[state=checked]:bg-primary data-[state=checked]:border-primary"
                        />
                    </div>

                    <div className="flex min-w-0 flex-1 flex-col gap-3">
                        <div className="flex items-start justify-between gap-2">
                            <Link
                                href={procurementShowUrl(userRole, procurement.id)}
                                className="text-primary dark:text-primary font-medium hover:underline"
                                aria-label={`View procurement ${procurement.id}`}
                            >
                                <span className="bg-primary/10 dark:bg-primary/20/30 rounded border border-blue-100 px-2 py-1 font-mono text-xs dark:border-blue-800/60">
                                    {procurement.id}
                                </span>
                            </Link>

                            <ProcurementRowActions
                                procurement={procurement}
                                userRole={userRole}
                                isArchived={procurement.is_archived}
                                orientation="vertical"
                                onOpenPreProcurementDialog={onOpenPreProcurementDialog}
                                onOpenPreBidDialog={onOpenPreBidDialog}
                                onOpenSupplementalBidBulletinDialog={onOpenSupplementalBidBulletinDialog}
                            />
                        </div>

                        <div>
                            <Link
                                href={procurementShowUrl(userRole, procurement.id)}
                                className="text-foreground hover:text-primary dark:text-foreground line-clamp-2 font-medium hover:underline"
                            >
                                {procurement.title}
                            </Link>
                        </div>

                        <div className="flex min-w-0 flex-col gap-2">
                            <div className="flex min-w-0 items-center gap-2">
                                <span className="text-muted-foreground shrink-0 text-xs font-medium">Stage:</span>
                                <TruncateBadge
                                    variant="outline"
                                    className={cn(getStageBadgeStyle(procurement.stage as Stage), 'border text-xs font-medium shadow-sm')}
                                    maxChars={20}
                                >
                                    {formatLabel(procurement.stage)}
                                </TruncateBadge>
                            </div>
                            <div className="flex min-w-0 items-center gap-2">
                                <span className="text-muted-foreground shrink-0 text-xs font-medium">Status:</span>
                                <TruncateBadge
                                    variant="outline"
                                    className={cn(getStatusBadgeStyle(procurement.current_status as Status), 'border text-xs font-medium shadow-sm')}
                                    maxChars={16}
                                >
                                    {formatLabel(procurement.current_status)}
                                </TruncateBadge>
                            </div>
                            {procurement.procurement_mode_label && (
                                <div className="flex min-w-0 items-center gap-2">
                                    <span className="text-muted-foreground shrink-0 text-xs font-medium">Mode:</span>
                                    <span className="min-w-0 truncate text-xs font-medium">{procurement.procurement_mode_label}</span>
                                </div>
                            )}
                        </div>

                        <div className="text-muted-foreground dark:text-muted-foreground flex items-center gap-4 text-sm">
                            <div className="flex items-center gap-1.5">
                                <FileIcon className="h-3.5 w-3.5" aria-hidden="true" />
                                <span>{procurement.document_count} docs</span>
                            </div>
                            <div className="flex items-center gap-1.5">
                                <CalendarIcon className="h-3.5 w-3.5" aria-hidden="true" />
                                <time dateTime={procurement.last_updated}>{formatDate(procurement.last_updated)}</time>
                            </div>
                        </div>
                    </div>
                </div>
            </CardContent>
        </Card>
    );
};
