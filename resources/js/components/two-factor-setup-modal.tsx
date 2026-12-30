import InputError from '@/components/input-error';
import { Button } from '@/components/ui/button';
import { Dialog, DialogContent, DialogDescription, DialogHeader, DialogTitle } from '@/components/ui/dialog';
import { InputOTP, InputOTPGroup, InputOTPSlot } from '@/components/ui/input-otp';
import { Spinner } from '@/components/ui/spinner';
import { useClipboard } from '@/hooks/use-clipboard';
import { OTP_MAX_LENGTH } from '@/hooks/use-two-factor-auth';
import { Form } from '@inertiajs/react';
import { REGEXP_ONLY_DIGITS } from 'input-otp';
import { Check, Copy, ScanLine } from 'lucide-react';
import { useCallback, useEffect, useMemo, useRef, useState } from 'react';
import AlertError from './alert-error';

function GridScanIcon() {
    return (
        <div className="border-border bg-card mb-3 rounded-full border p-0.5 shadow-sm">
            <div className="border-border bg-muted relative overflow-hidden rounded-full border p-2.5">
                <div className="absolute inset-0 grid grid-cols-5 opacity-50">
                    {Array.from({ length: 5 }, (_, i) => (
                        <div key={`col-${i + 1}`} className="border-border border-r last:border-r-0" />
                    ))}
                </div>
                <div className="absolute inset-0 grid grid-rows-5 opacity-50">
                    {Array.from({ length: 5 }, (_, i) => (
                        <div key={`row-${i + 1}`} className="border-border border-b last:border-b-0" />
                    ))}
                </div>
                <ScanLine className="text-foreground relative z-20 size-6" />
            </div>
        </div>
    );
}

function TwoFactorSetupStep({
    qrCodeSvg,
    manualSetupKey,
    buttonText,
    onNextStep,
    errors,
}: {
    qrCodeSvg: string | null;
    manualSetupKey: string | null;
    buttonText: string;
    onNextStep: () => void;
    errors: string[];
}) {
    const [copiedText, copy] = useClipboard();
    const IconComponent = copiedText === manualSetupKey ? Check : Copy;
    const qrCodeDataUrl = useMemo(
        () => (qrCodeSvg ? `data:image/svg+xml;charset=utf-8,${encodeURIComponent(qrCodeSvg)}` : null),
        [qrCodeSvg],
    );

    return (
        <>
            {errors?.length ? (
                <AlertError errors={errors} />
            ) : (
                <>
                    <div className="mx-auto flex max-w-md flex-col items-center gap-3 overflow-hidden">
                        <div className="border-border dark:bg-background mx-auto aspect-square w-64 max-w-full rounded-lg border-2 bg-white p-2 shadow-sm">
                            <div className="z-10 flex h-full w-full items-center justify-center">
                                {qrCodeDataUrl ? (
                                    <img
                                        src={qrCodeDataUrl}
                                        alt="Two-factor authentication QR code"
                                        className="h-full w-full object-contain"
                                    />
                                ) : (
                                    <Spinner className="text-muted-foreground size-8" />
                                )}
                            </div>
                        </div>
                        <p className="text-muted-foreground text-center text-sm">
                            Scan this QR code with Microsoft Authenticator or any authenticator app
                        </p>
                    </div>

                    <div className="flex w-full gap-5">
                        <Button className="w-full" onClick={onNextStep}>
                            {buttonText}
                        </Button>
                    </div>

                    <div className="relative flex w-full items-center justify-center">
                        <div className="bg-border absolute inset-0 top-1/2 h-px w-full" />
                        <span className="bg-card relative px-2 py-1 text-sm">
                            Can&apos;t scan? Enter the code manually
                        </span>
                    </div>

                    <div className="flex w-full gap-2">
                        <div className="border-border flex w-full items-stretch overflow-hidden rounded-xl border">
                            {!manualSetupKey ? (
                                <div className="bg-muted flex h-full w-full items-center justify-center p-3">
                                    <Spinner />
                                </div>
                            ) : (
                                <>
                                    <input
                                        id="two-factor-setup-key"
                                        name="setup_key"
                                        type="text"
                                        readOnly
                                        value={manualSetupKey}
                                        className="bg-background text-foreground h-full w-full p-3 outline-none"
                                        aria-label="Two-factor authentication setup key"
                                    />
                                    <button
                                        onClick={() => copy(manualSetupKey)}
                                        className="border-border hover:bg-muted border-l px-3"
                                    >
                                        <IconComponent className="w-4" />
                                    </button>
                                </>
                            )}
                        </div>
                    </div>
                </>
            )}
        </>
    );
}

function TwoFactorVerificationStep({ onClose, onBack }: { onClose: () => void; onBack: () => void }) {
    const [code, setCode] = useState<string>('');
    const pinInputContainerRef = useRef<HTMLDivElement>(null);

    useEffect(() => {
        setTimeout(() => {
            pinInputContainerRef.current?.querySelector('input')?.focus();
        }, 0);
    }, []);

    return (
        <Form
            action="/user/confirmed-two-factor-authentication"
            method="post"
            onSuccess={() => onClose()}
            resetOnError
            resetOnSuccess
        >
            {({ processing, errors }: { processing: boolean; errors?: { code?: string } }) => (
                <>
                    <div ref={pinInputContainerRef} className="relative flex w-full flex-col gap-3">
                        <div className="flex w-full flex-col items-center gap-3 py-2">
                            <InputOTP
                                id="otp"
                                name="code"
                                maxLength={OTP_MAX_LENGTH}
                                onChange={setCode}
                                disabled={processing}
                                pattern={REGEXP_ONLY_DIGITS}
                            >
                                <InputOTPGroup>
                                    {Array.from({ length: OTP_MAX_LENGTH }, (_, index) => (
                                        <InputOTPSlot key={index} index={index} />
                                    ))}
                                </InputOTPGroup>
                            </InputOTP>
                            <InputError message={errors?.code} />
                        </div>

                        <div className="flex w-full gap-5">
                            <Button
                                type="button"
                                variant="outline"
                                className="flex-1"
                                onClick={onBack}
                                disabled={processing}
                            >
                                Back
                            </Button>
                            <Button
                                type="submit"
                                className="flex-1"
                                disabled={processing || code.length < OTP_MAX_LENGTH}
                            >
                                Confirm
                            </Button>
                        </div>
                    </div>
                </>
            )}
        </Form>
    );
}

interface TwoFactorSetupModalProps {
    isOpen: boolean;
    onClose: () => void;
    requiresConfirmation: boolean;
    twoFactorEnabled: boolean;
    qrCodeSvg: string | null;
    manualSetupKey: string | null;
    clearSetupData: () => void;
    fetchSetupData: () => Promise<void>;
    errors: string[];
}

export default function TwoFactorSetupModal({
    isOpen,
    onClose,
    requiresConfirmation,
    twoFactorEnabled,
    qrCodeSvg,
    manualSetupKey,
    clearSetupData,
    fetchSetupData,
    errors,
}: TwoFactorSetupModalProps) {
    const [showVerificationStep, setShowVerificationStep] = useState<boolean>(false);

    const modalConfig = useMemo<{
        title: string;
        description: string;
        buttonText: string;
    }>(() => {
        if (twoFactorEnabled) {
            return {
                title: 'Two-Factor Authentication Enabled',
                description:
                    'Two-factor authentication is now enabled. Scan the QR code with your authenticator app or enter the setup key manually.',
                buttonText: 'Close',
            };
        }

        if (showVerificationStep) {
            return {
                title: 'Verify Authentication Code',
                description: 'Enter the 6-digit code from your authenticator app',
                buttonText: 'Continue',
            };
        }

        return {
            title: 'Enable Two-Factor Authentication',
            description:
                'Add extra security to your account by scanning the QR code with Microsoft Authenticator, Google Authenticator, or any TOTP authenticator app',
            buttonText: 'Continue',
        };
    }, [twoFactorEnabled, showVerificationStep]);

    const handleModalNextStep = useCallback(() => {
        if (requiresConfirmation) {
            setShowVerificationStep(true);

            return;
        }

        clearSetupData();
        onClose();
    }, [requiresConfirmation, clearSetupData, onClose]);

    const resetModalState = useCallback(() => {
        setShowVerificationStep(false);
        if (twoFactorEnabled) {
            clearSetupData();
        }
    }, [twoFactorEnabled, clearSetupData]);

    useEffect(() => {
        if (!isOpen) {
            resetModalState();

            return;
        }

        if (!qrCodeSvg) {
            void fetchSetupData();
        }
    }, [isOpen, qrCodeSvg, fetchSetupData, resetModalState]);

    return (
        <Dialog open={isOpen} onOpenChange={(open) => !open && onClose()}>
            <DialogContent className="sm:max-w-md">
                <DialogHeader className="flex items-center justify-center">
                    <GridScanIcon />
                    <DialogTitle>{modalConfig.title}</DialogTitle>
                    <DialogDescription className="text-center">{modalConfig.description}</DialogDescription>
                </DialogHeader>

                <div className="flex flex-col items-center gap-4">
                    {showVerificationStep ? (
                        <TwoFactorVerificationStep onClose={onClose} onBack={() => setShowVerificationStep(false)} />
                    ) : (
                        <TwoFactorSetupStep
                            qrCodeSvg={qrCodeSvg}
                            manualSetupKey={manualSetupKey}
                            buttonText={modalConfig.buttonText}
                            onNextStep={handleModalNextStep}
                            errors={errors}
                        />
                    )}
                </div>
            </DialogContent>
        </Dialog>
    );
}
