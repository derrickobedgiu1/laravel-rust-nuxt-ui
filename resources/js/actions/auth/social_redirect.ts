// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route, type Param } from '@/lib/route';

/** GET /auth/{provider}/redirect */
export const show = route<'get', [provider: Param]>('get', '/auth/{provider}/redirect');

export default { show };
