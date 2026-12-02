<script setup lang="ts">
import { Form } from '@inertiajs/vue3';
import TextInput from '@/components/TextInput.vue';
import PasswordInput from '@/components/PasswordInput.vue';
import SocialLogin from '@/components/SocialLogin.vue';
import TextLink from '@/components/TextLink.vue';
import passwordResetLink from '@/actions/auth/password_reset_link';
import registration from '@/actions/auth/registration';
import session from '@/actions/auth/session';
import type { SocialProvider } from '@/types';

defineOptions({
    layout: {
        title: 'Log in to your account',
        description: 'Enter your email and password below to log in',
    },
});

defineProps<{
    status?: string;
    canResetPassword: boolean;
    socialProviders: SocialProvider[];
}>();
</script>

<template>
    <UAlert
        v-if="status"
        color="success"
        variant="subtle"
        :title="status"
        class="mb-4"
    />

    <SocialLogin :providers="socialProviders" />

    <Form
        v-bind="session.store.form()"
        :reset-on-success="['password']"
        v-slot="{ errors, processing }"
        class="flex flex-col gap-6"
    >
        <div class="grid gap-6">
            <UFormField label="Email address" :error="errors.email">
                <TextInput
                    type="email"
                    name="email"
                    required
                    autofocus
                    autocomplete="email"
                    placeholder="email@example.com"
                />
            </UFormField>

            <UFormField label="Password" :error="errors.password">
                <template v-if="canResetPassword" #hint>
                    <TextLink
                        :href="passwordResetLink.create()"
                        class="text-sm"
                    >
                        Forgot your password?
                    </TextLink>
                </template>
                <PasswordInput
                    name="password"
                    required
                    autocomplete="current-password"
                    placeholder="Password"
                />
            </UFormField>

            <UCheckbox name="remember" label="Remember me" />

            <UButton
                type="submit"
                label="Log in"
                block
                class="mt-2"
                :loading="processing"
                data-test="login-button"
            />
        </div>

        <div class="text-center text-sm text-muted">
            Don't have an account?
            <TextLink :href="registration.create()">Sign up</TextLink>
        </div>
    </Form>
</template>
