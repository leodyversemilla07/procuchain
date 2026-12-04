import AppLayout from '@/layouts/app-layout';
import type { BreadcrumbItem } from '@/types';
import type { ReactNode } from 'react';

export default function BacSecretariatLayout({ children, breadcrumbs = [] }: { children: ReactNode; breadcrumbs?: BreadcrumbItem[] }) {
    return <AppLayout breadcrumbs={breadcrumbs}>{children}</AppLayout>;
}
