import { Button } from '@/components/ui/button';
import { Separator } from '@/components/ui/separator';
import { cn } from '@/lib/utils';
import { Link } from '@inertiajs/react';
import { type PropsWithChildren } from 'react';

const items = [
    { title: 'Profile', href: '/settings/profile' },
    { title: 'Password', href: '/settings/password' },
    { title: 'Email Notifications', href: '/settings/email-notification' },
    { title: 'Push Notifications', href: '/settings/push-notification' },
    { title: 'Notification Preferences', href: '/settings/notification-preferences' },
    { title: 'Two-Factor Authentication', href: '/settings/two-factor' },
    { title: 'Appearance', href: '/settings/appearance' },
];

export default function SettingsLayout({ children }: PropsWithChildren) {
    const currentPath = typeof window === 'undefined' ? '' : window.location.pathname;

    return (
        <div className="px-4 py-6">
            <header className="mb-8">
                <h1 className="text-2xl font-semibold">Settings</h1>
                <p className="text-muted-foreground mt-1 text-sm">Manage your profile and account security.</p>
            </header>

            <div className="flex flex-col gap-8 lg:flex-row">
                <aside className="w-full lg:w-48">
                    <nav className="flex flex-col gap-1">
                        {items.map((item) => (
                            <Button
                                key={item.href}
                                size="sm"
                                variant="ghost"
                                render={<Link href={item.href} prefetch />}
                                className={cn('w-full justify-start', currentPath === item.href && 'bg-muted')}
                            >
                                {item.title}
                            </Button>
                        ))}
                    </nav>
                </aside>

                <Separator className="lg:hidden" />
                <div className="w-full max-w-2xl">{children}</div>
            </div>
        </div>
    );
}
