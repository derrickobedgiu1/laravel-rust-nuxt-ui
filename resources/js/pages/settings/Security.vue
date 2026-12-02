<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import PasswordInput from '@/components/PasswordInput.vue';
import security from '@/actions/settings/security';

defineProps<{
    passwordRules: string;
    hasPassword: boolean;
}>();
</script>

<template>
    <h1 class="sr-only">Security settings</h1>

    <UPageCard
        :title="hasPassword ? 'Update password' : 'Set a password'"
        :description="
            hasPassword
                ? 'Ensure your account is using a long, random password to stay secure'
                : 'You signed up with a social account. Set a password to also log in with your email.'
        "
        variant="subtle"
    >
        <Form
            v-bind="security.update.form()"
            :options="{
                preserveScroll: true,
            }"
            reset-on-success
            :reset-on-error="[
                'password',
                'password_confirmation',
                'current_password',
            ]"
            class="space-y-6"
            v-slot="{ errors, processing }"
        >
            <UFormField
                v-if="hasPassword"
                label="Current password"
                :error="errors.current_password"
            >
                <PasswordInput
                    name="current_password"
                    autocomplete="current-password"
                    placeholder="Current password"
                />
            </UFormField>

            <UFormField label="New password" :error="errors.password">
                <PasswordInput
                    name="password"
                    autocomplete="new-password"
                    placeholder="New password"
                    :passwordrules="passwordRules"
                />
            </UFormField>

            <UFormField
                label="Confirm password"
                :error="errors.password_confirmation"
            >
                <PasswordInput
                    name="password_confirmation"
                    autocomplete="new-password"
                    placeholder="Confirm password"
                    :passwordrules="passwordRules"
                />
            </UFormField>

            <UButton
                type="submit"
                label="Save"
                :loading="processing"
                data-test="update-password-button"
            />
        </Form>
    </UPageCard>
</template>
