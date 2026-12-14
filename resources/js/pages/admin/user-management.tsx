import UserDetailsSheet from '@/components/admin/user-details-sheet';
import UserLoginHistorySheet from '@/components/admin/user-login-history-sheet';
import { HeroCard } from '@/components/hero-card';
import {
    AlertDialog,
    AlertDialogAction,
    AlertDialogCancel,
    AlertDialogContent,
    AlertDialogDescription,
    AlertDialogFooter,
    AlertDialogHeader,
    AlertDialogTitle,
} from '@/components/ui/alert-dialog';
import { Badge } from '@/components/ui/badge';
import { Button } from '@/components/ui/button';
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card';
import { Checkbox } from '@/components/ui/checkbox';
import {
    Dialog,
    DialogContent,
    DialogDescription,
    DialogFooter,
    DialogHeader,
    DialogTitle,
} from '@/components/ui/dialog';
import {
    DropdownMenu,
    DropdownMenuContent,
    DropdownMenuGroup,
    DropdownMenuItem,
    DropdownMenuLabel,
    DropdownMenuSeparator,
    DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu';
import { Empty, EmptyDescription, EmptyHeader, EmptyMedia, EmptyTitle } from '@/components/ui/empty';
import { Field, FieldDescription, FieldGroup, FieldLabel } from '@/components/ui/field';
import { Input } from '@/components/ui/input';
import { Label } from '@/components/ui/label';
import { RadioGroup, RadioGroupItem } from '@/components/ui/radio-group';
import { Select, SelectContent, SelectGroup, SelectItem, SelectTrigger, SelectValue } from '@/components/ui/select';
import { Skeleton } from '@/components/ui/skeleton';
import { Spinner } from '@/components/ui/spinner';
import {
    Pagination,
    PaginationContent,
    PaginationItem,
    PaginationNext,
    PaginationPrevious,
} from '@/components/ui/pagination';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '@/components/ui/table';
import { Textarea } from '@/components/ui/textarea';
import { useUserManagement } from '@/hooks/use-user-management';
import AppLayout from '@/layouts/app-layout';
import { getRoleBadgeColor, getRoleDisplayName, type User } from '@/types/user';
import { Head, router } from '@inertiajs/react';
import { cn } from 'cn';
import type { ColumnDef } from '@tanstack/react-table';
import {
    AlertTriangle,
    ArrowDown,
    ArrowUp,
    ArrowUpDown,
    CheckCircle2,
    Clock,
    Download,
    Edit,
    History,
    KeyRound,
    MoreHorizontal,
    Plus,
    RefreshCw,
    Search,
    Shield,
    Trash2,
    UserCheck,
    Users,
    X,
} from 'lucide-react';
import { useState } from 'react';
import { toast } from '@/components/ui/toast';

const roleFilterLabels: Record<string, string> = {
    all: 'All Roles',
    admin: 'Administrator',
    bac_chairman: 'BAC Chairman',
    bac_secretariat: 'BAC Secretariat',
    hope: 'HOPE',
};

const verificationFilterLabels: Record<string, string> = {
    all: 'All Users',
    verified: 'Verified',
    unverified: 'Unverified',
};

const breadcrumbs = [
    { title: 'Admin Dashboard', href: '/admin/dashboard' },
    { title: 'Users', href: '/admin/users' },
];

const sortableColumns = [
    { accessorKey: 'name', header: 'Name' },
    { accessorKey: 'email', header: 'Email' },
    { accessorKey: 'role', header: 'Role' },
] satisfies ColumnDef<User>[];

export default function AdminUserManagement() {
    const {
        filteredUsers,
        roles,
        stats,
        isCreateModalOpen,
        setIsCreateModalOpen,
        isEditModalOpen,
        setIsEditModalOpen,
        isDeleteDialogOpen,
        setIsDeleteDialogOpen,
        isBulkDeleteDialogOpen,
        setIsBulkDeleteDialogOpen,
        isDetailsDialogOpen,
        setIsDetailsDialogOpen,
        isLoginHistoryDialogOpen,
        setIsLoginHistoryDialogOpen,
        isResetPasswordDialogOpen,
        setIsResetPasswordDialogOpen,
        selectedUser,
        userToDelete,
        formData,
        setFormData,
        isLoading,
        isRefreshing,
        autoRefresh,
        toggleAutoRefresh,
        searchQuery,
        setSearchQuery,
        roleFilter,
        setRoleFilter,
        verificationFilter,
        setVerificationFilter,
        activeQuickFilter,
        handleRefresh,
        handleQuickFilter,
        handleCreateUser,
        handleEditUser,
        handleDeleteUser,
        confirmDeleteUser,
        handleBulkDelete,
        confirmBulkDelete,
        openEditModal,
        exportSelectedToCSV,
        viewDetails,
        viewLoginHistory,
        resetPassword,
        table,
        hasPermission,
    } = useUserManagement(sortableColumns);

    const selectedUsers = table.getFilteredSelectedRowModel().rows.map((row) => row.original);

    const [reason, setReason] = useState('');
    const [isSubmitting, setIsSubmitting] = useState(false);

    const handleReset = () => {
        if (!selectedUser) return;

        if (!reason.trim()) {
            toast.add({ type: 'error', title: 'Please provide a reason for the password reset' });
            return;
        }

        setIsSubmitting(true);

        router.post(
            `/admin/users/${selectedUser.id}/reset-password`,
            {
                reason: reason.trim(),
            },
            {
                preserveScroll: true,
                onSuccess: () => {
                    toast.add({ type: 'success', title: `Password reset email sent to ${selectedUser.email}` });
                    setReason('');
                    setIsResetPasswordDialogOpen(false);
                },
                onError: (errors) => {
                    console.error('Reset password error:', errors);
                    toast.add({ type: 'error', title: errors.message || 'Failed to send password reset email' });
                },
                onFinish: () => {
                    setIsSubmitting(false);
                },
            },
        );
    };

    const handleClose = () => {
        if (!isSubmitting) {
            setReason('');
            setIsResetPasswordDialogOpen(false);
        }
    };

    const { pageSize } = table.getState().pagination;
    const canGoPrevious = table.getCanPreviousPage();
    const canGoNext = table.getCanNextPage();
    const pageSizeItems = [
        ...[10, 25, 50, 100, 250].map((size) => ({ value: String(size), label: String(size) })),
        { value: '9999', label: 'All' },
    ];

    return (
        <AppLayout breadcrumbs={breadcrumbs}>
            <Head title="User Management" />
            <div className="from-background to-muted/20 flex h-full flex-1 flex-col gap-4 rounded-xl bg-linear-to-b p-4 sm:gap-6 sm:p-6">
                <HeroCard
                    icon={Users}
                    title="User Management"
                    description="Manage system users and their roles"
                    actions={
                        <div className="flex flex-wrap items-center gap-2">
                            <Button
                                onClick={handleRefresh}
                                disabled={isRefreshing}
                                variant="outline"
                                size="sm"
                                className="h-9 gap-1 sm:h-8 sm:gap-2"
                            >
                                {isRefreshing ? <Spinner /> : <RefreshCw />}
                                <span className="hidden sm:inline">Refresh</span>
                            </Button>
                            <Button
                                onClick={toggleAutoRefresh}
                                variant={autoRefresh ? 'default' : 'outline'}
                                size="sm"
                                className="h-9 gap-1 sm:h-8 sm:gap-2"
                            >
                                <Clock />
                                <span className="hidden sm:inline">Auto</span>
                            </Button>
                            {hasPermission('create users') && (
                                <Button
                                    onClick={() => setIsCreateModalOpen(true)}
                                    size="sm"
                                    className="h-9 gap-1 sm:h-8 sm:gap-2"
                                >
                                    <Plus />
                                    <span className="hidden sm:inline">Add User</span>
                                </Button>
                            )}
                        </div>
                    }
                />

                <div className="grid grid-cols-1 gap-3 sm:grid-cols-2 sm:gap-4 lg:grid-cols-3">
                    {[
                        {
                            label: 'Total Users',
                            value: stats.total,
                            icon: Users,
                            iconClassName: 'bg-primary/10 text-primary',
                        },
                        {
                            label: `Email Verified (${stats.verifiedPercentage}%)`,
                            value: stats.verified,
                            icon: CheckCircle2,
                            iconClassName: 'bg-primary/10 text-primary',
                        },
                        {
                            label: 'Administrators',
                            value: stats.admins,
                            icon: UserCheck,
                            iconClassName: 'bg-destructive/10 text-destructive',
                        },
                    ].map(({ label, value, icon: Icon, iconClassName }) => (
                        <Card key={label} className="shadow-sm">
                            <CardContent className="p-3 sm:p-4">
                                <div className="flex items-center justify-between">
                                    <div>
                                        <p className="text-muted-foreground text-xs font-medium sm:text-sm">{label}</p>
                                        <p className="text-xl font-bold sm:text-2xl">{value}</p>
                                    </div>
                                    <div className={cn('rounded-full p-1.5 sm:p-2', iconClassName)}>
                                        <Icon />
                                    </div>
                                </div>
                            </CardContent>
                        </Card>
                    ))}
                </div>

                <div className="flex flex-1 flex-col gap-3 sm:gap-4">
                    <>
                        <Card>
                            <CardContent className="p-3 sm:p-4">
                                <div className="flex flex-col gap-3 sm:gap-4">
                                    {/* Search and Filter Row */}
                                    <div className="flex flex-col gap-3 lg:flex-row lg:gap-4">
                                        <div className="relative flex-1">
                                            <Search className="text-muted-foreground absolute top-1/2 left-3 -translate-y-1/2" />
                                            <Input
                                                placeholder="Search users..."
                                                value={searchQuery}
                                                onChange={(e) => setSearchQuery(e.target.value)}
                                                className="h-10 pl-9 text-sm"
                                            />
                                        </div>
                                        <div className="grid grid-cols-1 gap-2 sm:grid-cols-2 sm:gap-3 lg:flex lg:gap-2">
                                            <Select
                                                value={roleFilter}
                                                onValueChange={(value) => value && setRoleFilter(value)}
                                            >
                                                <SelectTrigger className="h-10 w-full text-sm md:w-50 lg:w-45">
                                                    <SelectValue placeholder="Filter by role">
                                                        {() => roleFilterLabels[roleFilter] ?? 'Filter by role'}
                                                    </SelectValue>
                                                </SelectTrigger>
                                                <SelectContent>
                                                    <SelectGroup>
                                                        <SelectItem value="all">All Roles</SelectItem>
                                                        <SelectItem value="admin">Administrator</SelectItem>
                                                        <SelectItem value="bac_chairman">BAC Chairman</SelectItem>
                                                        <SelectItem value="bac_secretariat">BAC Secretariat</SelectItem>
                                                        <SelectItem value="hope">HOPE</SelectItem>
                                                    </SelectGroup>
                                                </SelectContent>
                                            </Select>
                                            <Select
                                                value={verificationFilter}
                                                onValueChange={(value) => value && setVerificationFilter(value)}
                                            >
                                                <SelectTrigger className="h-10 w-full text-sm md:w-50 lg:w-45">
                                                    <SelectValue placeholder="Email status">
                                                        {() =>
                                                            verificationFilterLabels[verificationFilter] ??
                                                            'Email status'
                                                        }
                                                    </SelectValue>
                                                </SelectTrigger>
                                                <SelectContent>
                                                    <SelectGroup>
                                                        <SelectItem value="all">All Users</SelectItem>
                                                        <SelectItem value="verified">Verified</SelectItem>
                                                        <SelectItem value="unverified">Unverified</SelectItem>
                                                    </SelectGroup>
                                                </SelectContent>
                                            </Select>
                                        </div>
                                    </div>

                                    {/* Quick Filter Chips */}
                                    <div className="scrollbar-hide -mx-3 flex items-center gap-2 overflow-x-auto px-3 pb-2 sm:mx-0 sm:gap-3 sm:px-0 sm:pb-0">
                                        <span className="text-muted-foreground shrink-0 text-xs font-medium sm:text-sm">
                                            Quick filters:
                                        </span>
                                        <div className="flex gap-2">
                                            <Button
                                                variant={activeQuickFilter === 'verified' ? 'default' : 'outline'}
                                                size="sm"
                                                onClick={() => handleQuickFilter('verified')}
                                                className="h-8 shrink-0 gap-1 px-3 text-xs whitespace-nowrap"
                                            >
                                                <CheckCircle2 />
                                                <span>Verified</span>
                                            </Button>
                                            <Button
                                                variant={activeQuickFilter === 'admin' ? 'default' : 'outline'}
                                                size="sm"
                                                onClick={() => handleQuickFilter('admin')}
                                                className="h-8 shrink-0 gap-1 px-3 text-xs whitespace-nowrap"
                                            >
                                                <UserCheck />
                                                <span>Admin</span>
                                            </Button>
                                            <Button
                                                variant={activeQuickFilter === 'unverified' ? 'default' : 'outline'}
                                                size="sm"
                                                onClick={() => handleQuickFilter('unverified')}
                                                className="h-8 shrink-0 gap-1 px-3 text-xs whitespace-nowrap"
                                            >
                                                <X />
                                                <span>Unverified</span>
                                            </Button>
                                        </div>
                                    </div>

                                    {/* Filter Info */}
                                    {(searchQuery || roleFilter !== 'all' || verificationFilter !== 'all') && (
                                        <div className="text-muted-foreground text-xs sm:text-sm">
                                            Showing {filteredUsers.length} of {filteredUsers.length} user(s)
                                            {selectedUsers.length > 0 && ` • ${selectedUsers.length} selected`}
                                        </div>
                                    )}
                                </div>
                            </CardContent>
                        </Card>

                        {/* Bulk Actions Bar */}
                        {selectedUsers.length > 0 && (
                            <div className="bg-accent/50 dark:bg-accent/20 border-accent dark:border-accent/40 flex flex-col gap-2 rounded-lg border p-3 sm:flex-row sm:items-center sm:justify-between sm:gap-3 sm:px-4">
                                <div className="flex items-center gap-2">
                                    <span className="text-accent-foreground dark:text-accent-foreground text-xs font-medium sm:text-sm">
                                        {selectedUsers.length} selected
                                    </span>
                                </div>
                                <div className="flex flex-col gap-2 sm:flex-row sm:items-center">
                                    <Button
                                        variant="outline"
                                        size="sm"
                                        onClick={exportSelectedToCSV}
                                        className="border-primary/20 dark:border-primary/30 text-primary dark:text-primary hover:bg-primary/10 dark:hover:bg-primary/20 h-9 w-full justify-center text-xs sm:h-8 sm:w-auto"
                                    >
                                        <Download className="mr-1.5 h-3.5 w-3.5" />
                                        <span>Export CSV</span>
                                    </Button>
                                    {hasPermission('delete users') && (
                                        <Button
                                            variant="destructive"
                                            size="sm"
                                            onClick={handleBulkDelete}
                                            className="h-9 w-full justify-center text-xs sm:h-8 sm:w-auto"
                                        >
                                            <Trash2 className="mr-1.5 h-3.5 w-3.5" />
                                            <span>Delete</span>
                                        </Button>
                                    )}
                                    <Button
                                        variant="ghost"
                                        size="sm"
                                        onClick={() => table.toggleAllPageRowsSelected(false)}
                                        className="text-muted-foreground hover:bg-muted hover:text-muted-foreground h-9 w-full justify-center text-xs sm:h-8 sm:w-auto"
                                    >
                                        <span>Clear</span>
                                    </Button>
                                </div>
                            </div>
                        )}
                    </>

                    <>
                        {filteredUsers.length === 0 && !isLoading && !isRefreshing ? (
                            <Card>
                                <CardContent className="flex justify-center px-4 py-8 sm:px-6 sm:py-10 md:py-12">
                                    <Empty>
                                        <EmptyHeader>
                                            <EmptyMedia variant="icon">
                                                <Users />
                                            </EmptyMedia>
                                        </EmptyHeader>
                                        <EmptyTitle>No users found</EmptyTitle>
                                        <EmptyDescription>
                                            {searchQuery || roleFilter !== 'all' || verificationFilter !== 'all'
                                                ? 'Try adjusting your search or filter criteria.'
                                                : 'Click "Add User" to create your first user'}
                                        </EmptyDescription>
                                    </Empty>
                                </CardContent>
                            </Card>
                        ) : (
                            <Card className="hidden md:block">
                                <CardContent className="p-0">
                                    <Table>
                                        <TableHeader>
                                            <TableRow>
                                                <TableHead>
                                                    <Checkbox
                                                        checked={table.getIsAllPageRowsSelected()}
                                                        indeterminate={
                                                            !table.getIsAllPageRowsSelected() &&
                                                            table.getIsSomePageRowsSelected()
                                                        }
                                                        onCheckedChange={(value) =>
                                                            table.toggleAllPageRowsSelected(value)
                                                        }
                                                        aria-label="Select all"
                                                    />
                                                </TableHead>
                                                {sortableColumns.map(({ accessorKey, header }) => {
                                                    const column = table.getColumn(accessorKey);
                                                    const direction = column?.getIsSorted();
                                                    return (
                                                        <TableHead
                                                            key={accessorKey}
                                                            aria-sort={
                                                                direction === 'asc'
                                                                    ? 'ascending'
                                                                    : direction === 'desc'
                                                                      ? 'descending'
                                                                      : undefined
                                                            }
                                                        >
                                                            <Button
                                                                variant="ghost"
                                                                onClick={() =>
                                                                    column?.toggleSorting(direction === 'asc')
                                                                }
                                                                className="-ml-4 h-10 md:h-8"
                                                            >
                                                                {header}
                                                                {direction === 'asc' ? (
                                                                    <ArrowUp data-icon="inline-end" />
                                                                ) : direction === 'desc' ? (
                                                                    <ArrowDown data-icon="inline-end" />
                                                                ) : (
                                                                    <ArrowUpDown
                                                                        data-icon="inline-end"
                                                                        className="opacity-50"
                                                                    />
                                                                )}
                                                            </Button>
                                                        </TableHead>
                                                    );
                                                })}
                                                <TableHead>Email Verified</TableHead>
                                                <TableHead />
                                            </TableRow>
                                        </TableHeader>
                                        <TableBody>
                                            {isLoading || isRefreshing ? (
                                                Array.from({ length: 5 }).map((_, index) => (
                                                    <TableRow key={index}>
                                                        <TableCell>
                                                            <Skeleton />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Skeleton className="h-4 w-32" />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Skeleton className="h-4 w-48" />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Skeleton className="h-5 w-24" />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Skeleton className="h-5 w-20" />
                                                        </TableCell>
                                                        <TableCell>
                                                            <Skeleton className="h-8 w-8 rounded" />
                                                        </TableCell>
                                                    </TableRow>
                                                ))
                                            ) : table.getRowModel().rows?.length ? (
                                                table.getRowModel().rows.map((row) => {
                                                    const user = row.original;
                                                    return (
                                                        <TableRow
                                                            key={row.id}
                                                            data-state={row.getIsSelected() && 'selected'}
                                                        >
                                                            <TableCell>
                                                                <Checkbox
                                                                    checked={row.getIsSelected()}
                                                                    onCheckedChange={(value) =>
                                                                        row.toggleSelected(value)
                                                                    }
                                                                    aria-label="Select row"
                                                                />
                                                            </TableCell>
                                                            <TableCell>
                                                                <div className="font-medium">{user.name}</div>
                                                            </TableCell>
                                                            <TableCell>
                                                                <div className="text-muted-foreground">
                                                                    {user.email}
                                                                </div>
                                                            </TableCell>
                                                            <TableCell>
                                                                <span
                                                                    className={`${getRoleBadgeColor(user.role)} inline-flex items-center rounded-md border px-3 py-1 text-xs font-medium`}
                                                                >
                                                                    {getRoleDisplayName(user.role)}
                                                                </span>
                                                            </TableCell>
                                                            <TableCell>
                                                                {user.email_verified_at ? (
                                                                    <span className="inline-flex items-center rounded-md border border-green-200 bg-green-100 px-2 py-1 text-xs text-green-800 dark:border-green-800/30 dark:bg-green-900/20 dark:text-green-200">
                                                                        Verified
                                                                    </span>
                                                                ) : (
                                                                    <span className="inline-flex items-center rounded-md border border-yellow-200 bg-yellow-100 px-2 py-1 text-xs text-yellow-800 dark:border-yellow-800/30 dark:bg-yellow-900/20 dark:text-yellow-200">
                                                                        Pending
                                                                    </span>
                                                                )}
                                                            </TableCell>
                                                            <TableCell>
                                                                <DropdownMenu>
                                                                    <DropdownMenuTrigger
                                                                        render={
                                                                            <Button
                                                                                variant="ghost"
                                                                                size="icon"
                                                                                className="size-10 md:size-8"
                                                                            />
                                                                        }
                                                                    >
                                                                        <span className="sr-only">Open menu</span>
                                                                        <MoreHorizontal />
                                                                    </DropdownMenuTrigger>
                                                                    <DropdownMenuContent align="end">
                                                                        <DropdownMenuGroup>
                                                                            <DropdownMenuLabel>
                                                                                Actions
                                                                            </DropdownMenuLabel>
                                                                            <DropdownMenuItem
                                                                                onClick={async () => {
                                                                                    try {
                                                                                        await navigator.clipboard.writeText(
                                                                                            user.email,
                                                                                        );
                                                                                        toast.add({
                                                                                            type: 'success',
                                                                                            title: 'Email copied to clipboard',
                                                                                            timeout: 3000,
                                                                                        });
                                                                                    } catch (error) {
                                                                                        toast.add({
                                                                                            type: 'error',
                                                                                            title: 'Failed to copy email',
                                                                                            description: String(error),
                                                                                            timeout: 5000,
                                                                                        });
                                                                                    }
                                                                                }}
                                                                            >
                                                                                Copy email
                                                                            </DropdownMenuItem>
                                                                            <DropdownMenuItem
                                                                                onClick={() => viewDetails(user)}
                                                                            >
                                                                                View Details
                                                                            </DropdownMenuItem>
                                                                            <DropdownMenuItem
                                                                                onClick={() => viewLoginHistory(user)}
                                                                            >
                                                                                <History />
                                                                                Login History
                                                                            </DropdownMenuItem>
                                                                        </DropdownMenuGroup>
                                                                        <DropdownMenuSeparator />
                                                                        <DropdownMenuGroup>
                                                                            <DropdownMenuItem
                                                                                onClick={() => resetPassword(user)}
                                                                            >
                                                                                <KeyRound />
                                                                                Reset Password
                                                                            </DropdownMenuItem>
                                                                        </DropdownMenuGroup>
                                                                        <DropdownMenuSeparator />
                                                                        <DropdownMenuGroup>
                                                                            {hasPermission('edit users') && (
                                                                                <DropdownMenuItem
                                                                                    onClick={() => openEditModal(user)}
                                                                                >
                                                                                    <Edit />
                                                                                    Edit user
                                                                                </DropdownMenuItem>
                                                                            )}
                                                                            {hasPermission('delete users') && (
                                                                                <DropdownMenuItem
                                                                                    onClick={() =>
                                                                                        handleDeleteUser(user)
                                                                                    }
                                                                                    variant="destructive"
                                                                                >
                                                                                    <Trash2 />
                                                                                    Delete user
                                                                                </DropdownMenuItem>
                                                                            )}
                                                                        </DropdownMenuGroup>
                                                                    </DropdownMenuContent>
                                                                </DropdownMenu>
                                                            </TableCell>
                                                        </TableRow>
                                                    );
                                                })
                                            ) : (
                                                <TableRow>
                                                    <TableCell
                                                        colSpan={sortableColumns.length + 3}
                                                        className="h-24 text-center"
                                                    >
                                                        No results.
                                                    </TableCell>
                                                </TableRow>
                                            )}
                                        </TableBody>
                                    </Table>
                                </CardContent>
                            </Card>
                        )}

                        {/* Mobile Card View */}
                        {filteredUsers.length > 0 && (
                            <div className="flex flex-col gap-3 md:hidden">
                                <div className="flex flex-col gap-4">
                                    {isLoading || isRefreshing
                                        ? Array.from({ length: 3 }).map((_, index) => (
                                              <Card key={index}>
                                                  <CardContent className="p-4">
                                                      <div className="flex flex-col gap-4">
                                                          <div className="flex items-start justify-between">
                                                              <div className="flex flex-1 flex-col gap-2">
                                                                  <Skeleton className="h-5 w-32" />
                                                                  <Skeleton className="h-4 w-48" />
                                                              </div>
                                                              <Skeleton className="h-8 w-8" />
                                                          </div>
                                                          <div className="flex flex-col gap-2">
                                                              <Skeleton className="h-4 w-full" />
                                                              <Skeleton className="h-4 w-full" />
                                                              <Skeleton className="h-4 w-2/3" />
                                                          </div>
                                                      </div>
                                                  </CardContent>
                                              </Card>
                                          ))
                                        : table.getRowModel().rows.map((row) => {
                                              const user = row.original;
                                              return (
                                                  <Card key={user.id}>
                                                      <CardHeader className="p-3 pb-2 sm:px-4 sm:py-3">
                                                          <div className="flex items-start justify-between gap-2">
                                                              <div className="flex min-w-0 flex-1 items-start gap-2">
                                                                  <div className="flex h-9 w-9 shrink-0 items-center justify-center">
                                                                      <Checkbox
                                                                          checked={row.getIsSelected()}
                                                                          onCheckedChange={(value) =>
                                                                              row.toggleSelected(!!value)
                                                                          }
                                                                      />
                                                                  </div>
                                                                  <div className="flex min-w-0 flex-1 flex-col gap-0.5">
                                                                      <CardTitle className="truncate text-sm leading-tight">
                                                                          {user.name}
                                                                      </CardTitle>
                                                                      <p className="text-muted-foreground truncate text-xs">
                                                                          {user.email}
                                                                      </p>
                                                                  </div>
                                                              </div>
                                                              <DropdownMenu>
                                                                  <DropdownMenuTrigger
                                                                      render={
                                                                          <Button
                                                                              variant="ghost"
                                                                              size="icon"
                                                                              className="size-10 md:size-8"
                                                                          />
                                                                      }
                                                                  >
                                                                      <MoreHorizontal />
                                                                  </DropdownMenuTrigger>
                                                                  <DropdownMenuContent align="end">
                                                                      <DropdownMenuGroup>
                                                                          <DropdownMenuLabel>Actions</DropdownMenuLabel>
                                                                          <DropdownMenuItem
                                                                              onClick={async () => {
                                                                                  try {
                                                                                      await navigator.clipboard.writeText(
                                                                                          user.email,
                                                                                      );
                                                                                      toast.add({
                                                                                          type: 'success',
                                                                                          title: 'Email copied',
                                                                                      });
                                                                                  } catch {
                                                                                      toast.add({
                                                                                          type: 'error',
                                                                                          title: 'Failed to copy',
                                                                                      });
                                                                                  }
                                                                              }}
                                                                          >
                                                                              Copy email
                                                                          </DropdownMenuItem>
                                                                          <DropdownMenuItem
                                                                              onClick={() => viewDetails(user)}
                                                                          >
                                                                              View Details
                                                                          </DropdownMenuItem>
                                                                          <DropdownMenuItem
                                                                              onClick={() => viewLoginHistory(user)}
                                                                          >
                                                                              <History />
                                                                              Login History
                                                                          </DropdownMenuItem>
                                                                      </DropdownMenuGroup>
                                                                      <DropdownMenuSeparator />
                                                                      <DropdownMenuGroup>
                                                                          <DropdownMenuItem
                                                                              onClick={() => resetPassword(user)}
                                                                          >
                                                                              <KeyRound />
                                                                              Reset Password
                                                                          </DropdownMenuItem>
                                                                      </DropdownMenuGroup>
                                                                      <DropdownMenuSeparator />
                                                                      <DropdownMenuGroup>
                                                                          {hasPermission('edit users') && (
                                                                              <DropdownMenuItem
                                                                                  onClick={() => openEditModal(user)}
                                                                              >
                                                                                  <Edit />
                                                                                  Edit user
                                                                              </DropdownMenuItem>
                                                                          )}
                                                                          {hasPermission('delete users') && (
                                                                              <DropdownMenuItem
                                                                                  onClick={() => handleDeleteUser(user)}
                                                                                  variant="destructive"
                                                                              >
                                                                                  <Trash2 />
                                                                                  Delete user
                                                                              </DropdownMenuItem>
                                                                          )}
                                                                      </DropdownMenuGroup>
                                                                  </DropdownMenuContent>
                                                              </DropdownMenu>
                                                          </div>
                                                      </CardHeader>
                                                      <CardContent className="flex flex-col gap-2.5 p-3 pt-0 sm:px-4">
                                                          <div className="flex items-center justify-between text-xs sm:text-sm">
                                                              <span className="text-muted-foreground">Role</span>
                                                              <Badge className={getRoleBadgeColor(user.role)}>
                                                                  {getRoleDisplayName(user.role)}
                                                              </Badge>
                                                          </div>
                                                          <div className="flex items-center justify-between text-xs sm:text-sm">
                                                              <span className="text-muted-foreground">
                                                                  Email Status
                                                              </span>
                                                              {user.email_verified_at ? (
                                                                  <Badge className="bg-primary/20 text-primary dark:bg-primary/20/20 dark:text-primary border border-green-200 text-xs dark:border-green-800/30">
                                                                      Verified
                                                                  </Badge>
                                                              ) : (
                                                                  <Badge className="bg-muted text-muted-foreground dark:bg-muted/20 dark:text-muted-foreground border border-yellow-200 text-xs dark:border-yellow-800/30">
                                                                      Pending
                                                                  </Badge>
                                                              )}
                                                          </div>
                                                          {user.blockchain_address && (
                                                              <div className="bg-muted/50 rounded p-2">
                                                                  <div className="text-muted-foreground mb-1 text-[10px] font-medium tracking-wide uppercase">
                                                                      Blockchain
                                                                  </div>
                                                                  <div className="font-mono text-[10px] leading-relaxed break-all">
                                                                      {user.blockchain_address}
                                                                  </div>
                                                              </div>
                                                          )}
                                                      </CardContent>
                                                  </Card>
                                              );
                                          })}
                                </div>
                            </div>
                        )}

                        {filteredUsers.length > 0 && (
                            <div className="flex flex-wrap items-center justify-between gap-4">
                                <Field orientation="horizontal" className="w-fit">
                                    <FieldLabel htmlFor="user-management-rows-per-page">Rows per page</FieldLabel>
                                    <Select
                                        items={pageSizeItems}
                                        value={String(pageSize)}
                                        onValueChange={(value) => {
                                            if (value !== null) table.setPageSize(Number(value));
                                        }}
                                    >
                                        <SelectTrigger className="w-20" id="user-management-rows-per-page">
                                            <SelectValue />
                                        </SelectTrigger>
                                        <SelectContent align="start">
                                            <SelectGroup>
                                                {pageSizeItems.map(({ value, label }) => (
                                                    <SelectItem key={value} value={value}>
                                                        {label}
                                                    </SelectItem>
                                                ))}
                                            </SelectGroup>
                                        </SelectContent>
                                    </Select>
                                </Field>
                                <Pagination className="mx-0 w-auto">
                                    <PaginationContent>
                                        <PaginationItem>
                                            <PaginationPrevious
                                                href={canGoPrevious ? '#' : undefined}
                                                aria-disabled={!canGoPrevious || undefined}
                                                tabIndex={canGoPrevious ? undefined : -1}
                                                className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                onClick={(event) => {
                                                    event.preventDefault();
                                                    if (canGoPrevious) table.previousPage();
                                                }}
                                            />
                                        </PaginationItem>
                                        <PaginationItem>
                                            <PaginationNext
                                                href={canGoNext ? '#' : undefined}
                                                aria-disabled={!canGoNext || undefined}
                                                tabIndex={canGoNext ? undefined : -1}
                                                className="aria-disabled:pointer-events-none aria-disabled:opacity-50"
                                                onClick={(event) => {
                                                    event.preventDefault();
                                                    if (canGoNext) table.nextPage();
                                                }}
                                            />
                                        </PaginationItem>
                                    </PaginationContent>
                                </Pagination>
                            </div>
                        )}
                    </>
                </div>

                <Dialog open={isCreateModalOpen} onOpenChange={setIsCreateModalOpen}>
                    <DialogContent className="sm:max-w-150 [&>button]:hidden">
                        <DialogHeader>
                            <DialogTitle>Create New User</DialogTitle>
                            <DialogDescription>
                                Add a new user to the system with their basic information and access credentials.
                            </DialogDescription>
                        </DialogHeader>

                        <form onSubmit={handleCreateUser} className="flex flex-col gap-4">
                            <FieldGroup>
                                <div className="grid grid-cols-2 gap-4">
                                    <Field>
                                        <FieldLabel htmlFor="name">
                                            Full Name
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="name"
                                            placeholder="Enter full name"
                                            value={formData.name}
                                            onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                                            required
                                        />
                                    </Field>

                                    <Field>
                                        <FieldLabel htmlFor="email">
                                            Email Address
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="email"
                                            type="email"
                                            placeholder="Enter email address"
                                            value={formData.email}
                                            onChange={(e) => setFormData({ ...formData, email: e.target.value })}
                                            required
                                        />
                                    </Field>
                                </div>

                                <Field>
                                    <FieldLabel htmlFor="role">
                                        Role
                                        <span className="text-destructive ml-1">*</span>
                                    </FieldLabel>
                                    <RadioGroup
                                        value={formData.role}
                                        onValueChange={(value) => setFormData({ ...formData, role: value })}
                                        required
                                        className="flex flex-wrap gap-4"
                                    >
                                        {roles.map((role) => (
                                            <div key={role} className="flex items-center gap-2">
                                                <RadioGroupItem value={role} id={role} />
                                                <Label htmlFor={role} className="cursor-pointer font-normal">
                                                    {getRoleDisplayName(role)}
                                                </Label>
                                            </div>
                                        ))}
                                    </RadioGroup>
                                </Field>

                                <div className="grid grid-cols-2 gap-4">
                                    <Field>
                                        <FieldLabel htmlFor="password">
                                            Password
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="password"
                                            type="password"
                                            placeholder="Enter secure password"
                                            value={formData.password}
                                            onChange={(e) => setFormData({ ...formData, password: e.target.value })}
                                            required
                                            autoComplete="new-password"
                                        />
                                    </Field>

                                    <Field>
                                        <FieldLabel htmlFor="password_confirmation">
                                            Confirm Password
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="password_confirmation"
                                            type="password"
                                            placeholder="Confirm password"
                                            value={formData.password_confirmation}
                                            onChange={(e) =>
                                                setFormData({ ...formData, password_confirmation: e.target.value })
                                            }
                                            required
                                            autoComplete="new-password"
                                        />
                                    </Field>
                                </div>
                            </FieldGroup>

                            <DialogFooter>
                                <Button type="button" variant="outline" onClick={() => setIsCreateModalOpen(false)}>
                                    Cancel
                                </Button>
                                <Button type="submit">
                                    <Plus />
                                    Create User
                                </Button>
                            </DialogFooter>
                        </form>
                    </DialogContent>
                </Dialog>
                <Dialog open={isEditModalOpen} onOpenChange={setIsEditModalOpen}>
                    <DialogContent className="sm:max-w-150 [&>button]:hidden">
                        <DialogHeader>
                            <DialogTitle>Edit User</DialogTitle>
                            <DialogDescription>Update user information and access permissions.</DialogDescription>
                        </DialogHeader>

                        <form onSubmit={handleEditUser} className="flex flex-col gap-4">
                            <FieldGroup>
                                <div className="grid grid-cols-2 gap-4">
                                    <Field>
                                        <FieldLabel htmlFor="edit_name">
                                            Full Name
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="edit_name"
                                            placeholder="Enter full name"
                                            value={formData.name}
                                            onChange={(e) => setFormData({ ...formData, name: e.target.value })}
                                            required
                                        />
                                    </Field>

                                    <Field>
                                        <FieldLabel htmlFor="edit_email">
                                            Email Address
                                            <span className="text-destructive ml-1">*</span>
                                        </FieldLabel>
                                        <Input
                                            id="edit_email"
                                            type="email"
                                            placeholder="Enter email address"
                                            value={formData.email}
                                            onChange={(e) => setFormData({ ...formData, email: e.target.value })}
                                            required
                                        />
                                    </Field>
                                </div>

                                <Field>
                                    <FieldLabel htmlFor="edit_role">
                                        Role
                                        <span className="text-destructive ml-1">*</span>
                                    </FieldLabel>
                                    <RadioGroup
                                        value={formData.role}
                                        onValueChange={(value) => setFormData({ ...formData, role: value })}
                                        required
                                        className="flex flex-wrap gap-4"
                                    >
                                        {roles.map((role) => (
                                            <div key={role} className="flex items-center gap-2">
                                                <RadioGroupItem value={role} id={`edit_${role}`} />
                                                <Label htmlFor={`edit_${role}`} className="cursor-pointer font-normal">
                                                    {getRoleDisplayName(role)}
                                                </Label>
                                            </div>
                                        ))}
                                    </RadioGroup>
                                </Field>

                                <div className="grid grid-cols-2 gap-4">
                                    <Field>
                                        <FieldLabel htmlFor="edit_password" className="text-muted-foreground">
                                            New Password
                                        </FieldLabel>
                                        <Input
                                            id="edit_password"
                                            type="password"
                                            placeholder="Leave blank to keep current"
                                            value={formData.password}
                                            onChange={(e) => setFormData({ ...formData, password: e.target.value })}
                                            autoComplete="new-password"
                                        />
                                        <FieldDescription>Leave blank to keep current password</FieldDescription>
                                    </Field>

                                    <Field>
                                        <FieldLabel
                                            htmlFor="edit_password_confirmation"
                                            className="text-muted-foreground"
                                        >
                                            Confirm New Password
                                        </FieldLabel>
                                        <Input
                                            id="edit_password_confirmation"
                                            type="password"
                                            placeholder="Confirm new password"
                                            value={formData.password_confirmation}
                                            onChange={(e) =>
                                                setFormData({ ...formData, password_confirmation: e.target.value })
                                            }
                                            autoComplete="new-password"
                                        />
                                    </Field>
                                </div>
                            </FieldGroup>

                            <DialogFooter>
                                <Button type="button" variant="outline" onClick={() => setIsEditModalOpen(false)}>
                                    Cancel
                                </Button>
                                <Button type="submit">
                                    <Edit />
                                    Update User
                                </Button>
                            </DialogFooter>
                        </form>
                    </DialogContent>
                </Dialog>
                <AlertDialog open={isDeleteDialogOpen} onOpenChange={setIsDeleteDialogOpen}>
                    <AlertDialogContent className="sm:max-w-125">
                        <AlertDialogHeader>
                            <AlertDialogTitle>Delete User Account</AlertDialogTitle>
                            <AlertDialogDescription>
                                This will deactivate the user account for{' '}
                                <span className="text-foreground font-semibold">{userToDelete?.name}</span>
                                {userToDelete?.email && <> ({userToDelete.email})</>}. The account can be restored by an
                                administrator.
                            </AlertDialogDescription>
                        </AlertDialogHeader>

                        <div className="flex flex-col gap-3">
                            <div className="bg-destructive/10 border-destructive/20 rounded-lg border p-4">
                                <p className="text-destructive mb-2 text-sm font-medium">This will:</p>
                                <ul className="text-muted-foreground flex flex-col gap-1 text-sm">
                                    <li>• Deactivate the user account and remove access</li>
                                    <li>• Revoke all permissions and roles</li>
                                    <li>• Record the deletion on the blockchain (immutable audit trail)</li>
                                </ul>
                            </div>
                            <div className="bg-primary/10 dark:bg-primary/10/20 rounded-lg border border-emerald-200 p-4 dark:border-emerald-900">
                                <div className="flex items-start gap-3">
                                    <Shield />
                                    <div>
                                        <p className="text-primary dark:text-primary text-sm font-medium">
                                            On-chain • Recoverable
                                        </p>
                                        <p className="text-muted-foreground mt-0.5 text-xs">
                                            The deletion event is recorded on the blockchain. Data remains replicated
                                            across all network nodes and can be restored by an authorized administrator.
                                        </p>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <AlertDialogFooter>
                            <AlertDialogCancel>Cancel</AlertDialogCancel>
                            <AlertDialogAction
                                onClick={confirmDeleteUser}
                                className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                            >
                                <Trash2 />
                                Delete User
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
                <AlertDialog open={isBulkDeleteDialogOpen} onOpenChange={setIsBulkDeleteDialogOpen}>
                    <AlertDialogContent className="sm:max-w-125">
                        <AlertDialogHeader>
                            <AlertDialogTitle>Delete Multiple Users</AlertDialogTitle>
                            <AlertDialogDescription>
                                This will deactivate{' '}
                                <span className="text-foreground font-semibold">
                                    {selectedUsers.length} user{selectedUsers.length !== 1 ? 's' : ''}
                                </span>
                                . These accounts can be restored by an administrator.
                            </AlertDialogDescription>
                        </AlertDialogHeader>

                        <div className="flex flex-col gap-3">
                            <div className="bg-destructive/10 border-destructive/20 rounded-lg border p-4">
                                <p className="text-destructive mb-2 text-sm font-medium">This will:</p>
                                <ul className="text-muted-foreground flex flex-col gap-1 text-sm">
                                    <li>• Deactivate the selected user accounts and remove access</li>
                                    <li>• Revoke all permissions and roles for these users</li>
                                    <li>• Record each deletion on the blockchain (immutable audit trail)</li>
                                </ul>
                            </div>

                            {/* List of users to be deleted */}
                            <div className="bg-muted/50 max-h-40 overflow-y-auto rounded-lg border p-3">
                                <p className="mb-2 text-sm font-medium">Users to be deleted:</p>
                                <div className="flex flex-col gap-1">
                                    {selectedUsers.map((user) => (
                                        <div key={user.id} className="text-sm">
                                            {user.name} ({user.email})
                                        </div>
                                    ))}
                                </div>
                            </div>

                            <div className="bg-primary/10 dark:bg-primary/10/20 rounded-lg border border-emerald-200 p-4 dark:border-emerald-900">
                                <div className="flex items-start gap-3">
                                    <Shield />
                                    <div>
                                        <p className="text-primary dark:text-primary text-sm font-medium">
                                            On-chain • Recoverable
                                        </p>
                                        <p className="text-muted-foreground mt-0.5 text-xs">
                                            Deletion events are recorded on the blockchain. Data remains replicated
                                            across all network nodes and can be restored by an authorized administrator.
                                        </p>
                                    </div>
                                </div>
                            </div>
                        </div>

                        <AlertDialogFooter>
                            <AlertDialogCancel>Cancel</AlertDialogCancel>
                            <AlertDialogAction
                                onClick={confirmBulkDelete}
                                className="bg-destructive text-destructive-foreground hover:bg-destructive/90"
                            >
                                <Trash2 />
                                Delete {selectedUsers.length} User{selectedUsers.length !== 1 ? 's' : ''}
                            </AlertDialogAction>
                        </AlertDialogFooter>
                    </AlertDialogContent>
                </AlertDialog>
                <UserDetailsSheet
                    open={isDetailsDialogOpen}
                    onOpenChange={setIsDetailsDialogOpen}
                    user={selectedUser ? { ...selectedUser } : null}
                />
                {selectedUser && (
                    <Dialog open={isResetPasswordDialogOpen} onOpenChange={handleClose}>
                        <DialogContent className="sm:max-w-md">
                            <DialogHeader>
                                <DialogTitle>Reset User Password</DialogTitle>
                                <DialogDescription>
                                    Send password reset link to {selectedUser.name} ({selectedUser.email})
                                </DialogDescription>
                            </DialogHeader>

                            <div className="flex flex-col gap-4">
                                {/* Warning */}
                                <div className="bg-muted/50 dark:bg-muted/10 flex items-start gap-3 rounded-lg border border-yellow-200 p-3 dark:border-yellow-900">
                                    <AlertTriangle />
                                    <div className="flex-1">
                                        <p className="text-muted-foreground dark:text-muted-foreground text-sm">
                                            This will send a password reset link to the user's email address. They will
                                            be able to choose their new password.
                                        </p>
                                    </div>
                                </div>

                                {/* Reason */}
                                <Field>
                                    <FieldLabel htmlFor="reset-reason">
                                        Reason for Reset
                                        <span className="text-destructive ml-1">*</span>
                                    </FieldLabel>
                                    <Textarea
                                        id="reset-reason"
                                        placeholder="e.g., User requested password reset, Security concern, Account recovery..."
                                        value={reason}
                                        onChange={(e) => setReason(e.target.value)}
                                        disabled={isSubmitting}
                                        rows={4}
                                        className="resize-none"
                                    />
                                    <FieldDescription>This will be logged for audit purposes</FieldDescription>
                                </Field>
                            </div>

                            <DialogFooter>
                                <Button variant="outline" onClick={handleClose} disabled={isSubmitting}>
                                    Cancel
                                </Button>
                                <Button
                                    onClick={handleReset}
                                    disabled={isSubmitting || !reason.trim()}
                                    variant="default"
                                >
                                    {isSubmitting ? (
                                        <>
                                            <Spinner data-icon="inline-start" /> Sending...
                                        </>
                                    ) : (
                                        'Send Reset Link'
                                    )}
                                </Button>
                            </DialogFooter>
                        </DialogContent>
                    </Dialog>
                )}
                <UserLoginHistorySheet
                    open={isLoginHistoryDialogOpen}
                    onOpenChange={setIsLoginHistoryDialogOpen}
                    userId={selectedUser?.id ?? null}
                    userName={selectedUser?.name}
                />
            </div>
        </AppLayout>
    );
}
