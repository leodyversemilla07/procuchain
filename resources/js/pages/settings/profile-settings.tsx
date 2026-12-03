import DeleteUser from '@/components/delete-user';
import HeadingSmall from '@/components/heading-small';
import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import AppLayout from '@/layouts/app-layout';
import SettingsLayout from '@/layouts/settings/layout';
import { type BreadcrumbItem, type SharedData } from '@/types';
import { Head, router, useForm, usePage } from '@inertiajs/react';

const breadcrumbs: BreadcrumbItem[] = [{ title: 'Profile settings', href: '/settings/profile' }];

interface Props {
    mustVerifyEmail: boolean;
    emailVerified: boolean;
}

export default function ProfileSettings({ mustVerifyEmail, emailVerified }: Props) {
    const { auth } = usePage<SharedData>().props;
    const { status } = usePage<{ status?: string }>().props;
    const user = auth.user;
    const { data, setData, patch, errors, processing, recentlySuccessful } = useForm({
        name: user?.name ?? '',
        email: user?.email ?? '',
    });

    if (!user) return null;

    const roleName = (role: string | null) =>
        ({ bac_secretariat: 'BAC Secretariat', bac_chairman: 'BAC Chairman', hope: 'HOPE', admin: 'Administrator' })[
            role ?? ''
        ] ??
        role ??
        'Unassigned';

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="Profile settings" />
            <SettingsLayout>
                <section className="flex flex-col gap-6">
                    <HeadingSmall title="Profile information" description="Update your name and email address." />

                    {mustVerifyEmail && !emailVerified && (
                        <div className="border-warning/30 bg-warning/10 flex flex-col gap-3 rounded-lg border p-4 text-sm">
                            <p>Your email address is not verified yet.</p>
                            {status === 'verification-link-sent' && (
                                <p className="text-primary font-medium">
                                    A new verification link has been sent to your email address.
                                </p>
                            )}
                            <Button
                                type="button"
                                variant="outline"
                                onClick={() => router.post('/email/verification-notification')}
                            >
                                Resend verification email
                            </Button>
                        </div>
                    )}

                    <form
                        onSubmit={(event) => {
                            event.preventDefault();
                            patch('/settings/profile', { preserveScroll: true });
                        }}
                        className="flex flex-col gap-5"
                    >
                        <div className="grid gap-2">
                            <Label htmlFor="name">Name</Label>
                            <Input
                                id="name"
                                autoComplete="name"
                                value={data.name}
                                onChange={(event) => setData('name', event.target.value)}
                            />
                            <InputError message={errors.name} />
                        </div>

                        <div className="grid gap-2">
                            <Label htmlFor="email">Email address</Label>
                            <Input
                                id="email"
                                type="email"
                                autoComplete="email"
                                value={data.email}
                                onChange={(event) => setData('email', event.target.value)}
                            />
                            <InputError message={errors.email} />
                        </div>

                        <div className="grid gap-2">
                            <Label htmlFor="role">Role</Label>
                            <Input id="role" value={roleName(user.role)} readOnly disabled />
                        </div>

                        <div className="grid gap-2">
                            <Label htmlFor="blockchain-address">Blockchain address</Label>
                            <Input id="blockchain-address" value={user.blockchain_address ?? ''} readOnly disabled />
                        </div>

                        <div className="flex items-center gap-4">
                            <Button disabled={processing}>Save profile</Button>
                            {recentlySuccessful && <span className="text-muted-foreground text-sm">Saved</span>}
                        </div>
                    </form>
                </section>
                <DeleteUser />
            </SettingsLayout>
        </AppLayout>
    );
}
