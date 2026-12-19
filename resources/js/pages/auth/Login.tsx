import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../../layouts/ShopLayout';

export default function Login({ shopName }: { shopName: string }) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Login (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Login</h1>
            <p className="mt-2 text-lg text-slate-600">Demo account দিয়ে ঢুকুন — আসল password ব্যবহার করবেন না।</p>
            <Form action="/login" method="post" className="mt-8 max-w-xl space-y-5 rounded-2xl bg-white p-6 shadow-sm">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="email" className="font-medium">Email</label>
                            <input id="email" name="email" type="email" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                        </div>
                        <div>
                            <label htmlFor="password" className="font-medium">Password</label>
                            <input id="password" name="password" type="password" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.password && <p className="mt-1 text-sm text-red-600">{errors.password}</p>}
                        </div>
                        <label className="flex items-center gap-2 text-sm">
                            <input type="checkbox" name="remember" value="true" /> Remember me
                        </label>
                        <button type="submit" disabled={processing} className="rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-teal-700 disabled:opacity-50">
                            {processing ? 'Checking...' : 'Login'}
                        </button>
                        <p className="text-sm text-slate-600">
                            Account নেই? <Link href="/register" className="font-medium text-teal-700">Register করুন</Link>
                        </p>
                    </>
                )}
            </Form>
        </ShopLayout>
    );
}
