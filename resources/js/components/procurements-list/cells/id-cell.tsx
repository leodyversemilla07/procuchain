import { SharedData } from '@/types';
import { procurementShowUrl } from '@/utils/procurement-urls';
import { Link, usePage } from '@inertiajs/react';

interface IdCellProps {
    id: string;
}

export const IdCell = ({ id }: IdCellProps) => {
    const { auth } = usePage<SharedData>().props;
    const userRole = auth?.role || auth?.user?.role || 'guest';

    return (
        <div className="text-primary dark:text-primary font-medium">
            <Link
                href={procurementShowUrl(userRole, id)}
                className="flex items-center transition-all duration-150 hover:underline"
                prefetch="hover"
                cacheFor="5m"
                aria-label={`View procurement ${id}`}
            >
                <span className="bg-primary/10 dark:bg-primary/20/30 rounded border border-blue-100 px-1.5 py-0.5 font-mono text-xs dark:border-blue-800/60">
                    {id}
                </span>
            </Link>
        </div>
    );
};
