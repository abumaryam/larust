<script lang="ts">
    import { Link } from '@inertiajs/svelte';

    import AdminLayout from '../../layouts/AdminLayout.svelte';

    interface Props {
        postsCount: number;
        categoriesCount: number;
    }

    let { postsCount, categoriesCount }: Props = $props();
</script>

<AdminLayout title="Dashboard">
    <div class="mx-auto max-w-5xl space-y-6">
        <div>
            <h1 class="text-2xl font-semibold tracking-tight text-zinc-900">Dashboard</h1>
            <p class="mt-1 text-sm text-zinc-600">Ringkasan data blog Larust KuliahPakDian.</p>
        </div>

        <div class="grid gap-5 sm:grid-cols-2">
            <!-- Total Posts Card -->
            <Link
                href="/admin/posts"
                class="group rounded-2xl border border-zinc-200 bg-white p-6 transition hover:border-[#3F2159]/30 hover:shadow-md"
            >
                <div class="flex items-start justify-between gap-4">
                    <div>
                        <p class="text-sm font-medium text-zinc-500">Total Post</p>
                        <p class="mt-2 text-4xl font-semibold tracking-tight text-zinc-900">{postsCount}</p>
                    </div>
                    <span
                        class="flex size-12 shrink-0 items-center justify-center rounded-xl bg-[#3F2159]/10 text-[#3F2159] transition group-hover:bg-[#3F2159] group-hover:text-white"
                    >
                        <svg class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M19.5 14.25v-2.625a3.375 3.375 0 0 0-3.375-3.375h-1.5A1.125 1.125 0 0 1 13.5 7.125v-1.5a3.375 3.375 0 0 0-3.375-3.375H8.25m0 12.75h7.5m-7.5 3H12M10.5 2.25H5.625c-.621 0-1.125.504-1.125 1.125v17.25c0 .621.504 1.125 1.125 1.125h12.75c.621 0 1.125-.504 1.125-1.125V11.25a9 9 0 0 0-9-9Z"
                            />
                        </svg>
                    </span>
                </div>
                <p class="mt-4 text-xs font-medium text-[#3F2159] group-hover:underline">Kelola Post →</p>
            </Link>

            <!-- Total Categories Card -->
            <Link
                href="/admin/categories"
                class="group rounded-2xl border border-zinc-200 bg-white p-6 transition hover:border-[#3F2159]/30 hover:shadow-md"
            >
                <div class="flex items-start justify-between gap-4">
                    <div>
                        <p class="text-sm font-medium text-zinc-500">Total Category</p>
                        <p class="mt-2 text-4xl font-semibold tracking-tight text-zinc-900">{categoriesCount}</p>
                    </div>
                    <span
                        class="flex size-12 shrink-0 items-center justify-center rounded-xl bg-[#3F2159]/10 text-[#3F2159] transition group-hover:bg-[#3F2159] group-hover:text-white"
                    >
                        <svg class="size-6" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M9.568 3H5.25A2.25 2.25 0 0 0 3 5.25v4.318c0 .597.237 1.17.659 1.591l9.581 9.581c.699.699 1.78.872 2.607.33a18.095 18.095 0 0 0 5.223-5.223c.542-.827.369-1.908-.33-2.607L11.16 3.66A2.25 2.25 0 0 0 9.568 3Z"
                            />
                            <path stroke-linecap="round" stroke-linejoin="round" d="M6 6h.008v.008H6V6Z" />
                        </svg>
                    </span>
                </div>
                <p class="mt-4 text-xs font-medium text-[#3F2159] group-hover:underline">Kelola Category →</p>
            </Link>
        </div>
    </div>
</AdminLayout>
