// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route, type Param } from '@/lib/route';

/** GET /reset-password/{token} */
export const create = route<'get', [token: Param]>('get', '/reset-password/{token}');

/** POST /reset-password */
export const store = route('post', '/reset-password');

export default { create, store };
