import HeadingSmall from '@/components/heading-small';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardDescription, CardHeader, CardTitle } from '@/components/ui/card';
import { Label } from '@/components/ui/label';
import { Separator } from '@/components/ui/separator';
import { Spinner } from '@/components/ui/spinner';
import { Switch } from '@/components/ui/switch';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem } from '@/types';
import { Head, router } from '@inertiajs/react';
import { Bell, BellOff, Mail, Smartphone } from 'lucide-react';
import { useState } from 'react';
import { toast } from '@/components/ui/toast';

interface NotificationPreferencesPageProps {
    emailNotificationsEnabled: boolean;
    notificationPreferences: Record<string, { email: boolean; push: boolean }>;
    categories: Record<string, Record<string, string>>;
    eventTypes: string[];
    channels: string[];
}

const breadcrumbs: BreadcrumbItem[] = [
    { title: 'Notification preferences', href: '/settings/notification-preferences' },
];

const eventTypeLabels: Record<string, string> = {
    procurement_stage_updates: 'Stage Updates',
    procurement_corrections: 'Corrections',
    document_uploads: 'Document Uploads',
    account_security: 'Account Security',
    user_invitations: 'User Invitations',
    system_announcements: 'System Announcements',
    integrity_breach: 'Integrity Breaches',
};

export default function NotificationPreferencesSettings({
    emailNotificationsEnabled: initialEmailEnabled,
    notificationPreferences: initialPreferences,
    categories,
}: NotificationPreferencesPageProps) {
    const [emailEnabled, setEmailEnabled] = useState(initialEmailEnabled);
    const [preferences, setPreferences] = useState(initialPreferences);
    const [isSaving, setIsSaving] = useState(false);
    const [hasChanges, setHasChanges] = useState(false);

    const togglePreference = (eventType: string, channel: 'email' | 'push', value: boolean) => {
        setPreferences((current) => ({
            ...current,
            [eventType]: { ...current[eventType], [channel]: value },
        }));
        setHasChanges(true);
    };

    const save = () => {
        setIsSaving(true);
        router.patch(
            '/settings/notification-preferences',
            { email_notifications_enabled: emailEnabled, notification_preferences: preferences },
            {
                preserveScroll: true,
                onSuccess: () => {
                    setHasChanges(false);
                    toast.add({ type: 'success', title: 'Notification preferences saved' });
                },
                onError: (errors) =>
                    toast.add({
                        type: 'error',
                        title: Object.values(errors).flat().join(', ') || 'Failed to save preferences',
                    }),
                onFinish: () => setIsSaving(false),
            },
        );
    };

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Notification preferences" />
            <SettingsLayout>
                <div className="flex flex-col gap-6">
                    <HeadingSmall
                        title="Notification preferences"
                        description="Choose which notifications you receive and through which channels."
                    />

                    <Card>
                        <CardHeader>
                            <CardTitle className="flex items-center gap-2 text-base">
                                {emailEnabled ? <Bell /> : <BellOff />}
                                Email notifications
                            </CardTitle>
                            <CardDescription>
                                This master switch controls email delivery. Push settings remain independent.
                            </CardDescription>
                        </CardHeader>
                        <CardContent>
                            <div className="flex items-center justify-between gap-4">
                                <div>
                                    <Label htmlFor="master-email" className="text-sm font-medium">
                                        Receive email notifications
                                    </Label>
                                    <p className="text-muted-foreground text-xs">
                                        Individual event settings below apply when email notifications are enabled.
                                    </p>
                                </div>
                                <Switch
                                    id="master-email"
                                    checked={emailEnabled}
                                    onCheckedChange={(value) => {
                                        setEmailEnabled(value);
                                        setHasChanges(true);
                                    }}
                                />
                            </div>
                        </CardContent>
                    </Card>

                    {Object.entries(categories).map(([category, events]) => (
                        <Card key={category}>
                            <CardHeader>
                                <CardTitle className="text-base">{category}</CardTitle>
                            </CardHeader>
                            <CardContent className="flex flex-col gap-4">
                                {Object.entries(events).map(([eventType, description]) => {
                                    const preference = preferences[eventType] ?? { email: false, push: false };
                                    const emailId = `${eventType}-email`;
                                    const pushId = `${eventType}-push`;

                                    return (
                                        <div key={eventType}>
                                            <div className="mb-3 grid grid-cols-1 gap-4 sm:grid-cols-3">
                                                <div className="flex flex-col gap-1">
                                                    <Badge variant="secondary" className="w-fit text-xs font-normal">
                                                        {eventTypeLabels[eventType] ?? eventType}
                                                    </Badge>
                                                    <p className="text-muted-foreground text-xs leading-relaxed">
                                                        {description}
                                                    </p>
                                                </div>
                                                <div className="flex items-center gap-6 sm:col-span-2">
                                                    <div className="flex items-center gap-2">
                                                        <Mail aria-hidden="true" />
                                                        <Switch
                                                            id={emailId}
                                                            checked={preference.email}
                                                            disabled={!emailEnabled}
                                                            onCheckedChange={(value) =>
                                                                togglePreference(eventType, 'email', value)
                                                            }
                                                        />
                                                        <Label htmlFor={emailId} className="text-xs">
                                                            Email
                                                        </Label>
                                                    </div>
                                                    <div className="flex items-center gap-2">
                                                        <Smartphone aria-hidden="true" />
                                                        <Switch
                                                            id={pushId}
                                                            checked={preference.push}
                                                            onCheckedChange={(value) =>
                                                                togglePreference(eventType, 'push', value)
                                                            }
                                                        />
                                                        <Label htmlFor={pushId} className="text-xs">
                                                            Push
                                                        </Label>
                                                    </div>
                                                </div>
                                            </div>
                                            <Separator />
                                        </div>
                                    );
                                })}
                            </CardContent>
                        </Card>
                    ))}

                    <div className="flex items-center justify-end gap-4 pt-2">
                        {hasChanges && <span className="text-muted-foreground text-xs">You have unsaved changes</span>}
                        <Button onClick={save} disabled={isSaving || !hasChanges}>
                            {isSaving ? <Spinner data-icon="inline-start" /> : null}
                            {isSaving ? 'Saving…' : 'Save preferences'}
                        </Button>
                    </div>
                </div>
            </SettingsLayout>
        </AppLayout>
    );
}
