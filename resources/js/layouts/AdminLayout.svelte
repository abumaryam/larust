<script lang="ts">
    import { Link, page } from '@inertiajs/svelte';
    import type { Snippet } from 'svelte';

    interface Props {
        title?: string;
        username?: string;
        children: Snippet;
    }

    interface NavItem {
        label: string;
        href: string;
        icon: 'dashboard' | 'category' | 'post';
    }

    let { title = 'Admin', username, children }: Props = $props();

    let sidebarOpen = $state(true);
    let mobileMenuOpen = $state(false);
    let userMenuOpen = $state(false);
    let userMenuRef: HTMLDivElement | undefined = $state();

    let displayName = $derived.by(() => {
        if (username) return username;
        const authUser = page.props.auth?.user;
        if (authUser && typeof authUser.name === 'string' && authUser.name.trim().length > 0) {
            return authUser.name;
        }
        return 'Admin';
    });

    let userInitial = $derived(displayName.charAt(0).toUpperCase());

    const navItems: NavItem[] = [
        { label: 'Dashboard', href: '/admin', icon: 'dashboard' },
        { label: 'Category', href: '/admin/categories', icon: 'category' },
        { label: 'Post', href: '/admin/posts', icon: 'post' },
    ];

    function isActive(href: string): boolean {
        const current = page.url.split('?')[0];
        if (href === '/admin') {
            return current === '/admin' || current === '/admin/dashboard';
        }
        return current === href || current.startsWith(`${href}/`);
    }

    function toggleSidebar() {
        if (typeof window !== 'undefined' && window.innerWidth < 1024) {
            mobileMenuOpen = !mobileMenuOpen;
        } else {
            sidebarOpen = !sidebarOpen;
        }
    }

    function closeMobileMenu() {
        mobileMenuOpen = false;
    }

    function toggleUserMenu() {
        userMenuOpen = !userMenuOpen;
    }

    function closeUserMenu() {
        userMenuOpen = false;
    }

    function handleWindowClick(event: MouseEvent) {
        if (!userMenuOpen || !userMenuRef) return;
        if (event.target instanceof Node && !userMenuRef.contains(event.target)) {
            userMenuOpen = false;
        }
    }

    function handleWindowKeydown(event: KeyboardEvent) {
        if (event.key === 'Escape' && userMenuOpen) {
            userMenuOpen = false;
        }
    }
</script>

<svelte:window onclick={handleWindowClick} onkeydown={handleWindowKeydown} />

<div class="flex min-h-screen bg-zinc-50 text-zinc-900">
    <!-- Mobile backdrop -->
    {#if mobileMenuOpen}
        <button
            type="button"
            aria-label="Close sidebar"
            onclick={closeMobileMenu}
            class="fixed inset-0 z-30 bg-zinc-950/40 backdrop-blur-[1px] lg:hidden"
        ></button>
    {/if}

    <!-- Sidebar -->
    <aside
        aria-label="Sidebar navigation"
        class={[
            'fixed inset-y-0 left-0 z-40 flex flex-col border-r border-white/10 bg-[#3F2159] text-white transition-all duration-200 lg:static lg:translate-x-0',
            mobileMenuOpen ? 'translate-x-0' : '-translate-x-full',
            sidebarOpen ? 'w-64' : 'w-64 lg:w-18',
        ]}
    >
        <!-- Brand -->
        <div class="flex h-16 shrink-0 items-center justify-between border-b border-white/10 px-4">
            <Link href="/admin" class="flex items-center gap-3 overflow-hidden" onclick={closeMobileMenu}>
                <span
                    class="flex size-8 shrink-0 items-center justify-center rounded-lg bg-white/15 text-sm font-semibold text-white"
                >
                    A
                </span>
                <span
                    class={[
                        'truncate text-sm font-semibold tracking-tight text-white transition-opacity duration-150',
                        sidebarOpen ? 'opacity-100' : 'lg:hidden',
                    ]}
                >
                    Admin Panel
                </span>
            </Link>

            <button
                type="button"
                aria-label="Close sidebar"
                onclick={closeMobileMenu}
                class="rounded-md p-1.5 text-white/80 hover:bg-white/10 hover:text-white lg:hidden"
            >
                <svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                    <path stroke-linecap="round" stroke-linejoin="round" d="M6 18 18 6M6 6l12 12" />
                </svg>
            </button>
        </div>

        <!-- Menu -->
        <nav class="flex-1 space-y-1 overflow-y-auto p-3">
            {#each navItems as item (item.href)}
                {@const active = isActive(item.href)}
                <Link
                    href={item.href}
                    onclick={closeMobileMenu}
                    aria-current={active ? 'page' : undefined}
                    title={sidebarOpen ? undefined : item.label}
                    class={[
                        'flex items-center gap-3 rounded-lg px-3 py-2 text-sm font-medium transition-colors',
                        active ? 'bg-white/20 text-white' : 'text-white/85 hover:bg-white/10 hover:text-white',
                        !sidebarOpen && 'lg:justify-center lg:px-2',
                    ]}
                >
                    {#if item.icon === 'dashboard'}
                        <svg
                            class="size-5 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.75"
                        >
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M3.75 6A2.25 2.25 0 0 1 6 3.75h2.25A2.25 2.25 0 0 1 10.5 6v2.25a2.25 2.25 0 0 1-2.25 2.25H6a2.25 2.25 0 0 1-2.25-2.25V6Zm0 9.75A2.25 2.25 0 0 1 6 13.5h2.25a2.25 2.25 0 0 1 2.25 2.25V18a2.25 2.25 0 0 1-2.25 2.25H6A2.25 2.25 0 0 1 3.75 18v-2.25Zm9.75-9.75A2.25 2.25 0 0 1 15.75 3.75H18A2.25 2.25 0 0 1 20.25 6v2.25A2.25 2.25 0 0 1 18 10.5h-2.25a2.25 2.25 0 0 1-2.25-2.25V6Zm0 9.75a2.25 2.25 0 0 1 2.25-2.25H18a2.25 2.25 0 0 1 2.25 2.25V18A2.25 2.25 0 0 1 18 20.25h-2.25A2.25 2.25 0 0 1 13.5 18v-2.25Z"
                            />
                        </svg>
                    {:else if item.icon === 'category'}
                        <svg
                            class="size-5 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.75"
                        >
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M9.568 3H5.25A2.25 2.25 0 0 0 3 5.25v4.318c0 .597.237 1.17.659 1.591l9.581 9.581c.699.699 1.78.872 2.607.33a18.095 18.095 0 0 0 5.223-5.223c.542-.827.369-1.908-.33-2.607L11.16 3.66A2.25 2.25 0 0 0 9.568 3Z"
                            />
                            <path stroke-linecap="round" stroke-linejoin="round" d="M6 6h.008v.008H6V6Z" />
                        </svg>
                    {:else}
                        <svg
                            class="size-5 shrink-0"
                            viewBox="0 0 24 24"
                            fill="none"
                            stroke="currentColor"
                            stroke-width="1.75"
                        >
                            <path
                                stroke-linecap="round"
                                stroke-linejoin="round"
                                d="M19.5 14.25v-2.625a3.375 3.375 0 0 0-3.375-3.375h-1.5A1.125 1.125 0 0 1 13.5 7.125v-1.5a3.375 3.375 0 0 0-3.375-3.375H8.25m0 12.75h7.5m-7.5 3H12M10.5 2.25H5.625c-.621 0-1.125.504-1.125 1.125v17.25c0 .621.504 1.125 1.125 1.125h12.75c.621 0 1.125-.504 1.125-1.125V11.25a9 9 0 0 0-9-9Z"
                            />
                        </svg>
                    {/if}
                    <span class={['truncate', !sidebarOpen && 'lg:hidden']}>{item.label}</span>
                </Link>
            {/each}
        </nav>
    </aside>

    <!-- Main Column -->
    <div class="flex min-w-0 flex-1 flex-col">
        <!-- Top Navbar -->
        <header class="sticky top-0 z-20 flex h-16 shrink-0 items-center border-b border-zinc-200 bg-white px-4 lg:px-6">
            <div class="flex items-center gap-3">
                <button
                    type="button"
                    aria-label="Toggle sidebar"
                    aria-expanded={sidebarOpen}
                    onclick={toggleSidebar}
                    class="inline-flex items-center justify-center rounded-lg border border-zinc-200 p-2 text-zinc-600 transition-colors hover:bg-zinc-100 hover:text-zinc-900"
                >
                    <svg class="size-5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75">
                        <path
                            stroke-linecap="round"
                            stroke-linejoin="round"
                            d="M3.75 6.75h16.5M3.75 12h16.5m-16.5 5.25h16.5"
                        />
                    </svg>
                </button>
                <span class="text-sm font-semibold text-zinc-900">{title}</span>
            </div>

            <!-- Right-aligned User Dropdown -->
            <div bind:this={userMenuRef} class="relative ml-auto">
                <button
                    type="button"
                    aria-haspopup="menu"
                    aria-expanded={userMenuOpen}
                    onclick={toggleUserMenu}
                    class="inline-flex cursor-pointer items-center gap-2.5 rounded-lg px-2.5 py-1.5 text-sm font-medium text-zinc-700 transition-colors hover:bg-zinc-100 hover:text-zinc-900"
                >
                    <span
                        class="flex size-7 items-center justify-center rounded-full bg-zinc-900 text-xs font-semibold text-white"
                    >
                        {userInitial}
                    </span>
                    <span class="max-w-36 truncate">{displayName}</span>
                    <svg
                        class={['size-4 text-zinc-500 transition-transform duration-150', userMenuOpen && 'rotate-180']}
                        viewBox="0 0 24 24"
                        fill="none"
                        stroke="currentColor"
                        stroke-width="1.75"
                    >
                        <path stroke-linecap="round" stroke-linejoin="round" d="m19.5 8.25-7.5 7.5-7.5-7.5" />
                    </svg>
                </button>

                {#if userMenuOpen}
                    <div
                        role="menu"
                        aria-label="User menu"
                        class="absolute right-0 mt-2 w-48 origin-top-right rounded-xl border border-zinc-200 bg-white p-1.5 shadow-lg shadow-zinc-950/5"
                    >
                        <Link
                            href="/admin/profile"
                            role="menuitem"
                            onclick={closeUserMenu}
                            aria-current={isActive('/admin/profile') ? 'page' : undefined}
                            class={[
                                'flex w-full items-center gap-2.5 rounded-lg px-3 py-2 text-sm font-medium transition-colors',
                                isActive('/admin/profile')
                                    ? 'bg-zinc-100 text-zinc-900'
                                    : 'text-zinc-700 hover:bg-zinc-100 hover:text-zinc-900',
                            ]}
                        >
                            <svg
                                class="size-4 text-zinc-500"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.75"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M15.75 6a3.75 3.75 0 1 1-7.5 0 3.75 3.75 0 0 1 7.5 0ZM4.501 20.118a7.5 7.5 0 0 1 14.998 0A17.933 17.933 0 0 1 12 21.75c-2.676 0-5.216-.584-7.499-1.632Z"
                                />
                            </svg>
                            <span>Profile</span>
                        </Link>

                        <div class="my-1 border-t border-zinc-100"></div>

                        <Link
                            href="/logout"
                            method="post"
                            as="button"
                            role="menuitem"
                            onclick={closeUserMenu}
                            class="flex w-full cursor-pointer items-center gap-2.5 rounded-lg px-3 py-2 text-left text-sm font-medium text-red-600 transition-colors hover:bg-red-50 hover:text-red-700"
                        >
                            <svg
                                class="size-4"
                                viewBox="0 0 24 24"
                                fill="none"
                                stroke="currentColor"
                                stroke-width="1.75"
                            >
                                <path
                                    stroke-linecap="round"
                                    stroke-linejoin="round"
                                    d="M15.75 9V5.25A2.25 2.25 0 0 0 13.5 3h-6a2.25 2.25 0 0 0-2.25 2.25v13.5A2.25 2.25 0 0 0 7.5 21h6a2.25 2.25 0 0 0 2.25-2.25V15m3 0 3-3m0 0-3-3m3 3H9"
                                />
                            </svg>
                            <span>Logout</span>
                        </Link>
                    </div>
                {/if}
            </div>
        </header>

        <!-- Page Content -->
        <main class="flex-1 p-6">
            {@render children()}
        </main>
    </div>
</div>
