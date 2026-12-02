<script setup lang="ts">
import { redirect } from '@/routes/social';
import type { SocialProvider } from '@/routes/social';

defineProps<{
    providers: SocialProvider[];
}>();

const labels: Record<SocialProvider, { label: string; icon: string }> = {
    google: { label: 'Continue with Google', icon: 'i-simple-icons-google' },
    github: { label: 'Continue with GitHub', icon: 'i-simple-icons-github' },
    microsoft: {
        label: 'Continue with Microsoft',
        icon: 'i-simple-icons-microsoft',
    },
};
</script>

<template>
    <div v-if="providers.length" class="mb-6 space-y-6">
        <div class="grid gap-3">
            <!-- A full page load, since the provider's login page is on another site... -->
            <UButton
                v-for="provider in providers"
                :key="provider"
                :to="redirect(provider)"
                external
                :label="labels[provider].label"
                :icon="labels[provider].icon"
                color="neutral"
                variant="outline"
                block
            />
        </div>

        <USeparator label="Or continue with email" />
    </div>
</template>
