import Footer from '@/components/footer';
import Header from '@/components/header';
import type { BreadcrumbItem } from '@/types';
import { Link } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function BacSecretariatLayout({ children, breadcrumbs = [] }: { children: ReactNode; breadcrumbs?: BreadcrumbItem[] }) {
    return (
        <div className="flex min-h-screen flex-col">
            <Header />
            <main className="container mx-auto w-full max-w-7xl flex-1 px-4 py-8 sm:px-8">
                {breadcrumbs.length > 0 && (
                    <nav aria-label="Breadcrumb" className="text-muted-foreground mb-5 flex flex-wrap gap-2 text-sm">
                        {breadcrumbs.map((item, index) => (
                            <span key={`${item.href}-${item.title}`} className="inline-flex items-center gap-2">
                                {index > 0 && <span aria-hidden="true">/</span>}
                                {item.href && item.href !== '#' ? <Link href={item.href} className="hover:text-foreground">{item.title}</Link> : <span>{item.title}</span>}
                            </span>
                        ))}
                    </nav>
                )}
                {children}
            </main>
            <Footer />
        </div>
    );
}
