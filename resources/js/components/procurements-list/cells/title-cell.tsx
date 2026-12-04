import { Tooltip, TooltipContent, TooltipTrigger } from '@/components/ui/tooltip';
import { useIsTruncated } from '@/hooks/use-is-truncated';
import { ProcurementListItem, SharedData } from '@/types';
import { procurementShowUrl } from '@/utils/procurement-urls';
import { Link, usePage } from '@inertiajs/react';
import { useRef } from 'react';

interface TitleCellProps {
    procurement: ProcurementListItem;
}

export const TitleCell = ({ procurement }: TitleCellProps) => {
    const textRef = useRef<HTMLDivElement>(null);
    const isTruncated = useIsTruncated(textRef, procurement.title);
    const { auth } = usePage<SharedData>().props;
    const userRole = auth?.role || auth?.user?.role || 'guest';

    const titleContent = (
        <div ref={textRef} className="max-w-[280px] truncate font-medium" title={procurement.title}>
            <Link
                href={procurementShowUrl(userRole, procurement.id)}
                className="hover:text-primary dark:text-foreground text-gray-900 transition-colors duration-150 hover:underline"
                prefetch="hover"
                cacheFor="5m"
                aria-label={`View procurement: ${procurement.title}`}
            >
                {procurement.title}
            </Link>
        </div>
    );

    return isTruncated ? (
        <Tooltip>
            <TooltipTrigger render={titleContent} />
            <TooltipContent className="font-medium">{procurement.title}</TooltipContent>
        </Tooltip>
    ) : (
        titleContent
    );
};
