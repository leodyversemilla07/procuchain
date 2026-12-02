import Footer from '@/components/footer';
import Header from '@/components/header';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export function AdminSettingsLayout({ title, children }: { title: string; children: ReactNode }) {
    return (
        <div className="flex min-h-screen flex-col">
            <Header />
            <main className="container mx-auto w-full max-w-7xl flex-1 space-y-6 px-4 py-10">
                <div className="flex flex-wrap items-center justify-between gap-4">
                    <div>
                        <p className="text-muted-foreground text-sm">Administration</p>
                        <h1 className="text-2xl font-semibold tracking-tight">{title}</h1>
                    </div>
                    <nav className="flex gap-4 text-sm">
                        <Link href="/admin/workflow-config" className="text-primary hover:underline">Workflow configuration</Link>
                        <Link href="/admin/stage-documents" className="text-primary hover:underline">Stage documents</Link>
                    </nav>
                </div>
                {children}
            </main>
            <Footer />
        </div>
    );
}
