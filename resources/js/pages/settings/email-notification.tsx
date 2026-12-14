import { Badge } from '@/components/ui/badge';
import { Label } from '@/components/ui/label';
import { Switch } from '@/components/ui/switch';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem } from '@/types';
import { Head, router } from '@inertiajs/react';
import { useState } from 'react';
import { toast } from '@/components/ui/toast';

interface Props {
    emailNotificationsEnabled: boolean;
}

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Email notification settings', href: '/settings/email-notification' }];

export default function EmailNotificationSettings({ emailNotificationsEnabled }: Props) {
    const [enabled, setEnabled] = useState(emailNotificationsEnabled);
    const [isLoading, setIsLoading] = useState(false);

    const handleToggle = (next: boolean) => {
        setIsLoading(true);
        router.patch(
            '/settings/email-notification',
            { email_notifications_enabled: next },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setEnabled(next);
                    toast.add({
                        type: 'success',
                        title: next ? 'Email notifications enabled' : 'Email notifications disabled',
                    });
                },
                onError: () => toast.add({ type: 'error', title: 'Failed to update email notification settings' }),
                onFinish: () => setIsLoading(false),
            },
        );
    };

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Email notification settings" />
            <SettingsLayout>
                <div className="flex flex-col gap-6">
                    <div>
                        <h1 className="text-lg font-medium">Email notifications</h1>
                        <p className="text-muted-foreground text-sm">Manage security and system email notifications.</p>
                    </div>

                    <div className="flex flex-col items-start gap-4">
                        <Badge variant={enabled ? 'default' : 'destructive'}>{enabled ? 'Enabled' : 'Disabled'}</Badge>
                        <p className="text-muted-foreground">
                            {enabled
                                ? "You'll receive account security and other important system notifications."
                                : 'Email notifications are disabled. Turn them on to receive important account security notices.'}
                        </p>
                        <div className="flex w-full items-center justify-between rounded-lg border p-4">
                            <div className="flex flex-col gap-0.5">
                                <Label htmlFor="email-notifications" className="text-base">
                                    Enable email notifications
                                </Label>
                                <p className="text-muted-foreground text-sm">
                                    Receive security alerts and system updates by email.
                                </p>
                            </div>
                            <Switch
                                id="email-notifications"
                                checked={enabled}
                                onCheckedChange={handleToggle}
                                disabled={isLoading}
                            />
                        </div>
                    </div>
                </div>
            </SettingsLayout>
        </AppLayout>
    );
}
