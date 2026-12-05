<script lang="ts">
    interface Props {
        greeting: {
            title: string;
        };
    }

    let { greeting }: Props = $props();
</script>

<main class="flex min-h-screen items-center justify-center bg-white text-[#1b1b18]">
    <h1 class="text-4xl font-semibold tracking-tight">{greeting.title}</h1>
</main>
