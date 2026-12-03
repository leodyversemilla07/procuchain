import { Button } from '@/components/ui/button';
import AuthLayout from '@/layouts/auth-layout';
import { Head, Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

interface Props {
    email: string;
    status?: string;
}

export default function VerifyEmail({ email, status }: Props) {
    const [processing, setProcessing] = useState(false);
    const sharedStatus = usePage<{ status?: string }>().props.status;
    const message = status ?? sharedStatus;

    return (
        <AuthLayout
            title="Verify your email"
            description="Confirm your email address to keep your account information up to date."
        >
            <Head title="Email verification" />
            <div className="flex flex-col gap-6 text-center">
                <p className="text-muted-foreground text-sm">
                    We sent a verification link to <span className="text-foreground font-medium">{email}</span>. Open
                    the link to verify this address.
                </p>
                {message === 'verification-link-sent' && (
                    <p className="text-primary text-sm font-medium">A fresh verification link has been sent.</p>
                )}
                {message && message !== 'verification-link-sent' && (
                    <p className="text-primary text-sm font-medium">{message}</p>
                )}
                <Button
                    disabled={processing}
                    onClick={() =>
                        router.post(
                            '/email/verification-notification',
                            {},
                            {
                                onStart: () => setProcessing(true),
                                onFinish: () => setProcessing(false),
                            },
                        )
                    }
                >
                    Resend verification email
                </Button>
                <Link
                    href="/logout"
                    method="post"
                    as="button"
                    className="text-muted-foreground hover:text-foreground text-sm underline underline-offset-4"
                >
                    Log out
                </Link>
            </div>
        </AuthLayout>
    );
}
