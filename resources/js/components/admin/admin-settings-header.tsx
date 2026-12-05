import { Link } from '@inertiajs/react';

export function AdminSettingsHeader({ title }: { title: string }) {
    return (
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
    );
}
