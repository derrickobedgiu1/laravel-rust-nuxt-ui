// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route, type Param } from '@/lib/route';

/** GET /auth/{provider}/callback */
export const show = route<'get', [provider: Param]>('get', '/auth/{provider}/callback');

export default { show };
