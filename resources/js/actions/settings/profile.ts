// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route } from '@/lib/route';

/** GET /settings/profile */
export const edit = route('get', '/settings/profile');

/** PATCH /settings/profile */
export const update = route('patch', '/settings/profile');

/** DELETE /settings/profile */
export const destroy = route('delete', '/settings/profile');

export default { edit, update, destroy };
