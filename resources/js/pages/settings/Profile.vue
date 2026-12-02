<script setup lang="ts">
import { Form, Link, usePage } from '@inertiajs/vue3';
import { computed } from 'vue';
import TextInput from '@/components/TextInput.vue';
import DeleteUser from '@/components/DeleteUser.vue';
import emailVerificationNotification from '@/actions/auth/email_verification_notification';
import profile from '@/actions/settings/profile';

defineProps<{
    mustVerifyEmail: boolean;
    hasPassword: boolean;
}>();

const page = usePage();
const user = computed(() => page.props.auth.user);
</script>

<template>
    <h1 class="sr-only">Profile settings</h1>

    <UPageCard
        title="Profile"
        description="Update your name and email address"
        variant="subtle"
    >
        <Form
            v-bind="profile.update.form()"
            class="space-y-6"
            v-slot="{ errors, processing }"
        >
            <UFormField label="Name" :error="errors.name">
                <TextInput
                    name="name"
                    :default-value="user.name"
                    required
                    autocomplete="name"
                    placeholder="Full name"
                />
            </UFormField>

            <UFormField label="Email address" :error="errors.email">
                <TextInput
                    type="email"
                    name="email"
                    :default-value="user.email"
                    required
                    autocomplete="username"
                    placeholder="Email address"
                />
            </UFormField>

            <div v-if="mustVerifyEmail && !user.email_verified_at">
                <p class="-mt-4 text-sm text-muted">
                    Your email address is unverified.
                    <Link
                        :href="emailVerificationNotification.store()"
                        as="button"
                        class="decoration-accented text-highlighted underline underline-offset-4 transition-colors duration-300 ease-out hover:decoration-current"
                    >
                        Click here to re-send the verification email.
                    </Link>
                </p>

                <p
                    v-if="page.props.status === 'verification-link-sent'"
                    class="mt-2 text-sm font-medium text-success"
                >
                    A new verification link has been sent to your email address.
                </p>
            </div>

            <UButton
                type="submit"
                label="Save"
                :loading="processing"
                data-test="update-profile-button"
            />
        </Form>
    </UPageCard>

    <DeleteUser :has-password="hasPassword" />
</template>
