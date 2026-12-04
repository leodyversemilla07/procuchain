import AppLayout from '@/layouts/app-layout';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export function AdminSettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <AppLayout>
            <div className="flex flex-1 flex-col gap-6 p-4 sm:p-6">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <p className="text-muted-foreground text-sm">Administration</p>
                        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                    </div>
                    <nav className="flex gap-4 text-sm">
                        <Link href="/admin/workflow-config" className="text-primary hover:underline">
                            Workflow configuration
                        </Link>
                        <Link href="/admin/stage-documents" className="text-primary hover:underline">
                            Stage documents
                        </Link>
                    </nav>
                </div>
                {children}
            </div>
        </AppLayout>
    );
}
