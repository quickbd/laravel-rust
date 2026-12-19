import { Form, Head, Link } from '@inertiajs/react';
import ShopLayout from '../../layouts/ShopLayout';

export default function Register({ shopName }: { shopName: string }) {
    return (
        <ShopLayout shopName={shopName}>
            <Head title="Register (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Register</h1>
            <p className="mt-2 text-lg text-slate-600">শেখার জন্য demo account — আসল password ব্যবহার করবেন না।</p>
            <Form action="/register" method="post" className="mt-8 max-w-xl space-y-5 rounded-2xl bg-white p-6 shadow-sm">
                {({ errors, processing }) => (
                    <>
                        <div>
                            <label htmlFor="name" className="font-medium">Name</label>
                            <input id="name" name="name" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <div>
                            <label htmlFor="email" className="font-medium">Email</label>
                            <input id="email" name="email" type="email" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.email && <p className="mt-1 text-sm text-red-600">{errors.email}</p>}
                        </div>
                        <div>
                            <label htmlFor="password" className="font-medium">Password (কমপক্ষে 8 অক্ষর)</label>
                            <input id="password" name="password" type="password" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                            {errors.password && <p className="mt-1 text-sm text-red-600">{errors.password}</p>}
                        </div>
                        <div>
                            <label htmlFor="password_confirmation" className="font-medium">Password আবার লিখুন</label>
                            <input id="password_confirmation" name="password_confirmation" type="password" className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2" />
                        </div>
                        <button type="submit" disabled={processing} className="rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-teal-700 disabled:opacity-50">
                            {processing ? 'Creating...' : 'Register'}
                        </button>
                        <p className="text-sm text-slate-600">
                            Account আছে? <Link href="/login" className="font-medium text-teal-700">Login করুন</Link>
                        </p>
                    </>
                )}
            </Form>
        </ShopLayout>
    );
}
