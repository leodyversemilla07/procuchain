import '../css/app.css';

import { Toaster } from '@/components/ui/sonner';
import { TooltipProvider } from '@/components/ui/tooltip';
import { initializeTheme } from '@/hooks/use-appearance';
import { createInertiaApp, router } from '@inertiajs/react';
import { useEffect } from 'react';

const appName = import.meta.env.VITE_APP_NAME || 'ProcuChain';

void createInertiaApp({
    serverHead: true,
    title: (title) => (title ? `${title} - ${appName}` : appName),
    withApp(app) {
        return (
            <TooltipProvider delay={0}>
                {app}
                <Toaster />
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

function ThemeInitializer() {
    useEffect(() => {
        initializeTheme();
    }, []);

    return null;
}
