import { Form, Head, Link, usePage } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface AdminProduct {
    id: number;
    name: string;
    price: number;
    stock: number;
    stock_status: 'out' | 'low' | 'ok';
    image_path: string | null;
    category: string | null;
}

interface Category {
    id: number;
    name: string;
}

// Class 21: admin product তালিকা — খোঁজা, category ও stock দিয়ে ছাঁকা,
// পাতায় পাতায় ভাগ। Stock অবস্থা server হিসাব করে পাঠায়।
export default function AdminProducts({
    shopName,
    products,
    categories,
    filters,
    pagination,
}: {
    shopName: string;
    products: AdminProduct[];
    categories: Category[];
    filters: { q: string; category_id: number | null; stock: string };
    pagination: { total: number; per_page: number; current_page: number; last_page: number };
}) {
    const { toast } = usePage().flash;

    const pageUrl = (page: number) => {
        const params = new URLSearchParams();
        if (filters.q) params.set('q', filters.q);
        if (filters.category_id) params.set('category_id', String(filters.category_id));
        if (filters.stock) params.set('stock', filters.stock);
        params.set('page', String(page));
        return `/admin/products?${params.toString()}`;
    };

    const badge = (p: AdminProduct) =>
        p.stock_status === 'out' ? (
            <span className="rounded-full bg-red-100 px-2 py-0.5 text-xs font-semibold text-red-800">
                Stock শেষ
            </span>
        ) : p.stock_status === 'low' ? (
            <span className="rounded-full bg-amber-100 px-2 py-0.5 text-xs font-semibold text-amber-800">
                Stock কম ({p.stock})
            </span>
        ) : (
            <span className="rounded-full bg-teal-50 px-2 py-0.5 text-xs font-semibold text-teal-800">
                Stock {p.stock}
            </span>
        );

    return (
        <ShopLayout shopName={shopName}>
            <Head title="Admin Products (Demo)" />
            <div className="flex flex-wrap items-center justify-between gap-3">
                <h1 className="text-4xl font-bold text-slate-900">Admin Products</h1>
                <Link
                    href="/products/create"
                    className="rounded-lg bg-teal-700 px-5 py-2.5 font-medium text-white hover:bg-teal-800"
                >
                    Add Product
                </Link>
            </div>
            <p className="mt-2 text-lg text-slate-600">
                মোট {pagination.total}টি product (নমুনা data) — পাতা {pagination.current_page} /{' '}
                {pagination.last_page}
            </p>

            {typeof toast === 'string' && (
                <p className="mt-6 rounded-xl bg-teal-50 px-4 py-3 font-medium text-teal-800">{toast}</p>
            )}

            <Form
                action="/admin/products"
                method="get"
                className="mt-8 flex flex-wrap items-end gap-3 rounded-2xl bg-white p-5 shadow-sm"
            >
                <div>
                    <label htmlFor="q" className="font-medium">নাম দিয়ে খুঁজুন</label>
                    <input
                        id="q"
                        name="q"
                        defaultValue={filters.q}
                        className="mt-1 block rounded-lg border border-slate-300 px-3 py-2"
                    />
                </div>
                <div>
                    <label htmlFor="category_id" className="font-medium">Category</label>
                    <select
                        id="category_id"
                        name="category_id"
                        defaultValue={filters.category_id ?? ''}
                        className="mt-1 block rounded-lg border border-slate-300 px-3 py-2"
                    >
                        <option value="">সব category</option>
                        {categories.map((c) => (
                            <option key={c.id} value={c.id}>{c.name}</option>
                        ))}
                    </select>
                </div>
                <div>
                    <label htmlFor="stock" className="font-medium">Stock</label>
                    <select
                        id="stock"
                        name="stock"
                        defaultValue={filters.stock}
                        className="mt-1 block rounded-lg border border-slate-300 px-3 py-2"
                    >
                        <option value="">সব</option>
                        <option value="low">কম (1–5)</option>
                        <option value="out">শেষ (0)</option>
                    </select>
                </div>
                <button
                    type="submit"
                    className="rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-teal-700"
                >
                    খুঁজুন
                </button>
            </Form>

            <div className="mt-6 overflow-hidden rounded-2xl bg-white shadow-sm">
                <table className="w-full text-left">
                    <thead className="bg-slate-50 text-sm text-slate-500">
                        <tr>
                            <th className="px-5 py-3">ছবি</th>
                            <th className="px-5 py-3">Product</th>
                            <th className="px-5 py-3">Category</th>
                            <th className="px-5 py-3">দাম (টাকা)</th>
                            <th className="px-5 py-3">Stock</th>
                            <th className="px-5 py-3">কাজ</th>
                        </tr>
                    </thead>
                    <tbody>
                        {products.map((p) => (
                            <tr key={p.id} className="border-t border-slate-100">
                                <td className="px-5 py-3">
                                    {p.image_path ? (
                                        <img
                                            src={`/storage/${p.image_path}`}
                                            alt={p.name}
                                            className="h-12 w-12 rounded-lg object-cover"
                                        />
                                    ) : (
                                        <span className="flex h-12 w-12 items-center justify-center rounded-lg bg-slate-100 font-bold text-slate-500">
                                            {p.name.charAt(0)}
                                        </span>
                                    )}
                                </td>
                                <td className="px-5 py-3 font-medium">{p.name}</td>
                                <td className="px-5 py-3">{p.category ?? '—'}</td>
                                <td className="px-5 py-3">{p.price}</td>
                                <td className="px-5 py-3">{badge(p)}</td>
                                <td className="px-5 py-3">
                                    <div className="flex items-center gap-3">
                                        <Link
                                            href={`/products/${p.id}/edit`}
                                            className="font-medium text-teal-700 hover:underline"
                                        >
                                            Edit
                                        </Link>
                                        <Form
                                            action={`/products/${p.id}/delete`}
                                            method="post"
                                            onSubmit={(event) => {
                                                if (!window.confirm(`Delete ${p.name}? This cannot be undone.`)) {
                                                    event.preventDefault();
                                                }
                                            }}
                                        >
                                            <button type="submit" className="font-medium text-red-700 hover:underline">
                                                Delete
                                            </button>
                                        </Form>
                                    </div>
                                </td>
                            </tr>
                        ))}
                        {products.length === 0 && (
                            <tr>
                                <td colSpan={6} className="px-5 py-8 text-center text-slate-500">
                                    এই শর্তে কোনো product নেই
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>

            <div className="mt-6 flex items-center gap-3">
                {pagination.current_page > 1 && (
                    <Link href={pageUrl(pagination.current_page - 1)} className="rounded-lg bg-white px-4 py-2 shadow-sm">
                        আগের পাতা
                    </Link>
                )}
                <span className="text-slate-600">
                    পাতা {pagination.current_page} / {pagination.last_page}
                </span>
                {pagination.current_page < pagination.last_page && (
                    <Link href={pageUrl(pagination.current_page + 1)} className="rounded-lg bg-white px-4 py-2 shadow-sm">
                        পরের পাতা
                    </Link>
                )}
            </div>
        </ShopLayout>
    );
}
