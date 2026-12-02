import { route } from './route';

export const notice = route('get', '/verify-email');
export const send = route('post', '/email/verification-notification');
