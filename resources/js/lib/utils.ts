import type { InertiaLinkProps } from '@inertiajs/react';

/** Resolve an Inertia link target to its URL string. */
export function toUrl(url: NonNullable<InertiaLinkProps['href']>): string {
    return typeof url === 'string' ? url : url.url;
}

/**
 * The CSRF token the PreventRequestForgery middleware writes to the XSRF-TOKEN
 * cookie on every response. The Inertia client sends it back on its own; plain
 * `fetch` calls have to send it in an X-XSRF-TOKEN header.
 */
export function xsrfToken(): string {
    const match = document.cookie.match(/XSRF-TOKEN=([^;]+)/);
    return match ? decodeURIComponent(match[1]) : '';
}

export const MAX_FILE_SIZE = 50 * 1024 * 1024; // 50MB to match backend limits

export function formatBytes(bytes: number, decimals = 2): string {
    if (bytes === 0) return '0 Bytes';

    const k = 1024;
    const dm = decimals < 0 ? 0 : decimals;
    const sizes = ['Bytes', 'KB', 'MB', 'GB'];
    const i = Math.floor(Math.log(bytes) / Math.log(k));

    return parseFloat((bytes / Math.pow(k, i)).toFixed(dm)) + ' ' + sizes[i];
}

export function isPdfFile(file: File | null): boolean {
    if (!file) return false;

    if (file.type && file.type === 'application/pdf') {
        return true;
    }

    if (!file.type || file.type === 'application/octet-stream') {
        return file.name ? file.name.toLowerCase().endsWith('.pdf') : false;
    }

    return false;
}

export function validateFile(file: File | null): { isValid: boolean; errorMessage?: string } {
    if (!file) {
        return { isValid: true };
    }

    if (file.size > MAX_FILE_SIZE) {
        return {
            isValid: false,
            errorMessage: `File size exceeds the limit of ${formatBytes(MAX_FILE_SIZE)}`,
        };
    }

    if (!isPdfFile(file)) {
        return {
            isValid: false,
            errorMessage: 'Only PDF files are accepted',
        };
    }

    return { isValid: true };
}

export function truncateAtWord(value: string | null | undefined, maxChars: number): { label: string; title?: string } {
    const text = value ?? '';
    if (text.length <= maxChars) return { label: text };

    const prefix = text.slice(0, maxChars);
    const lastSpace = prefix.lastIndexOf(' ');
    return { label: `${lastSpace > 0 ? prefix.slice(0, lastSpace) : prefix}…`, title: text };
}

export const formatRelativeDate = (dateString: string): string => {
    if (!dateString) return '';
    const date = new Date(dateString);
    if (isNaN(date.getTime())) return '';
    const now = new Date();
    const diffInSeconds = Math.floor((now.getTime() - date.getTime()) / 1000);

    if (diffInSeconds < 60) {
        return 'Just now';
    }

    if (diffInSeconds < 3600) {
        return `${Math.floor(diffInSeconds / 60)} min ago`;
    }

    if (diffInSeconds < 86400) {
        return `${Math.floor(diffInSeconds / 3600)} hr ago`;
    }

    if (diffInSeconds < 604800) {
        return `${Math.floor(diffInSeconds / 86400)} day ago`;
    }

    return date.toLocaleDateString('en-US', {
        month: 'short',
        day: 'numeric',
        year: 'numeric',
        hour: 'numeric',
        minute: '2-digit',
    });
};
