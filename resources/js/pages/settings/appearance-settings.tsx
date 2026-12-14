import AppearanceToggleTab from '@/components/appearance-tabs';
import HeadingSmall from '@/components/heading-small';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem } from '@/types';
import { Head } from '@inertiajs/react';

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Appearance settings', href: '/settings/appearance' }];

export default function AppearanceSettings() {
    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Appearance settings" />
            <SettingsLayout>
                <section className="flex flex-col gap-6">
                    <HeadingSmall title="Appearance" description="Choose light, dark, or system theme." />
                    <AppearanceToggleTab className="self-start" />
                </section>
            </SettingsLayout>
        </AppLayout>
    );
}
