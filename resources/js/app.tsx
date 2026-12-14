import '../css/app.css';

import { Toaster } from '@/components/ui/toast';
import { TooltipProvider } from '@/components/ui/tooltip';
import { initializeTheme } from '@/hooks/use-appearance';
import { createInertiaApp, router } from '@inertiajs/react';
import { useEffect } from 'react';

const appName = import.meta.env.VITE_APP_NAME || 'ProcuChain';

declare global {
    interface Window {
        __procuchainInertiaStarted?: boolean;
    }
}

// Vite's React refresh re-imports this module after an edit, so guard the boot to keep a
// single React root attached to the page.
if (typeof window === 'undefined' || !window.__procuchainInertiaStarted) {
    if (typeof window !== 'undefined') {
        window.__procuchainInertiaStarted = true;
    }

    void createInertiaApp({
        serverHead: true,
        title: (title) => (title ? `${title} - ${appName}` : appName),
        withApp(app) {
            return (
                <TooltipProvider delay={0}>
                    <Toaster timeout={4000}>{app}</Toaster>
                    <ThemeInitializer />
                </TooltipProvider>
            );
        },
        progress: {
            color: '#4B5563',
        },
    });

    if (import.meta.env.DEV && typeof document !== 'undefined') {
        document.addEventListener('laravel:restarted', (event) => {
            event.preventDefault();
            router.reload();
        });
    }
}

function ThemeInitializer() {
    useEffect(() => {
        initializeTheme();
    }, []);

    return null;
}
