export type Method = 'get' | 'post' | 'put' | 'patch' | 'delete';

export type Param = string | number;

export type Route<M extends Method, P extends unknown[]> = {
    (...params: P): { url: string; method: M };
    url: (...params: P) => string;
    form: (...params: P) => { action: string; method: M };
};

/**
 * Builds a helper for one route of src/routes/web.rs. The files in
 * resources/js/actions call this; vite.config.ts generates them.
 */
export function route<M extends Method, P extends Param[] = []>(
    method: M,
    uri: string,
): Route<M, P> {
    const url = (...params: P) => fill(uri, params);

    return Object.assign((...params: P) => ({ url: url(...params), method }), {
        url,
        form: (...params: P) => ({ action: url(...params), method }),
    });
}

function fill(uri: string, params: Param[]): string {
    let index = 0;

    return uri.replace(/\{(\*)?\w+\??\}/g, (_, wildcard) => {
        const value = params[index++];

        if (value === undefined) {
            return '';
        }

        const text = String(value);

        return wildcard
            ? text.split('/').map(encodeURIComponent).join('/')
            : encodeURIComponent(text);
    });
}
