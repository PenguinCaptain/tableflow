import qs from "qs";
import * as yup from "yup";

export function parseQuery<T extends yup.AnyObject, TSchema extends yup.ObjectSchema<T>>(
    query: string,
    schema: TSchema
): T {
    const parsed = qs.parse(query);

    return schema.validateSync(parsed) as T;
}

export function stringifyQuery(object: yup.AnyObject): string {
    return qs.stringify(object);
}
