// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route } from '@/lib/route';

/** GET /login */
export const create = route('get', '/login');

/** POST /login */
export const store = route('post', '/login');

/** POST /logout */
export const destroy = route('post', '/logout');

export default { create, store, destroy };
