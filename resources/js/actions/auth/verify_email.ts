// Generated from `route:list --json` by vite.config.ts. Do not edit.
import { route, type Param } from '@/lib/route';

/** GET /verify-email/{id}/{hash} */
export const show = route<'get', [id: Param, hash: Param]>('get', '/verify-email/{id}/{hash}');

export default { show };
