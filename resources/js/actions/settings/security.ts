// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route } from '@/lib/route';

/** GET /settings/security */
export const edit = route('get', '/settings/security');

/** PUT /settings/password */
export const update = route('put', '/settings/password');

export default { edit, update };
