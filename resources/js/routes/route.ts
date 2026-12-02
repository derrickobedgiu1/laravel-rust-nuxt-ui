export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

export type Route<M extends Method = Method> = {
    (): { url: string; method: M };
    url: () => string;
    form: () => { action: string; method: M };
};

export function route<M extends Method>(method: M, url: string): Route<M> {
    return Object.assign(() => ({ url, method }), {
        url: () => url,
        form: () => ({ action: url, method }),
    });
}
