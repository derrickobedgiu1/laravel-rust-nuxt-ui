<script setup lang="ts">
import { Link } from '@inertiajs/vue3';
import AppLogoIcon from '@/components/AppLogoIcon.vue';
import welcome from '@/actions/welcome';

defineProps<{
    error: {
        status: number;
        message: string;
    };
}>();
</script>

<template>
    <div
        class="flex min-h-svh flex-col items-center justify-center gap-6 bg-default p-6"
    >
        <Link :href="welcome.show()">
            <AppLogoIcon class="size-9 fill-current text-highlighted" />
        </Link>
        <div class="flex items-center gap-4 text-muted">
            <span
                class="border-r border-default pr-4 text-lg font-medium text-highlighted"
            >
                {{ error.status }}
            </span>
            <p class="text-sm">{{ error.message }}</p>
        </div>
    </div>
</template>
