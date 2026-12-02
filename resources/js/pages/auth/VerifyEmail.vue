<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import TextLink from '@/components/TextLink.vue';
import emailVerificationNotification from '@/actions/auth/email_verification_notification';
import session from '@/actions/auth/session';

defineOptions({
    layout: {
        title: 'Email verification',
        description:
            'Please verify your email address by clicking on the link we just emailed to you.',
    },
});

defineProps<{
    status?: string;
}>();
</script>

<template>
    <UAlert
        v-if="status === 'verification-link-sent'"
        color="success"
        variant="subtle"
        title="A new verification link has been sent to the email address you provided during registration."
        class="mb-4"
    />
    <UAlert
        v-else-if="status"
        color="warning"
        variant="subtle"
        :title="status"
        class="mb-4"
    />

    <Form
        v-bind="emailVerificationNotification.store.form()"
        class="space-y-6 text-center"
        v-slot="{ processing }"
    >
        <UButton
            type="submit"
            label="Resend verification email"
            color="neutral"
            variant="subtle"
            :loading="processing"
        />

        <TextLink
            :href="session.destroy()"
            as="button"
            class="mx-auto block text-sm"
        >
            Log out
        </TextLink>
    </Form>
</template>
