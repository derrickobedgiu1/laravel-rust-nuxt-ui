export type SocialProvider = 'google' | 'github' | 'microsoft';

export function redirect(provider: SocialProvider): string {
    return `/auth/${provider}/redirect`;
}
