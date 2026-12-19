import { Form, Head, usePage } from '@inertiajs/react';
import ShopLayout from '../layouts/ShopLayout';

interface Category {
    id: number;
    name: string;
    products_count: number;
}

interface AdminCategoriesProps {
    shopName: string;
    categories: Category[];
}

// Class 20: admin category পরিচালনা — তৈরি, নাম বদল, মোছা (শুধু admin)।
export default function AdminCategories({ shopName, categories }: AdminCategoriesProps) {
    const { toast } = usePage().flash;

    return (
        <ShopLayout shopName={shopName}>
            <Head title="Admin Categories (Demo)" />
            <h1 className="text-4xl font-bold text-slate-900">Categories</h1>
            <p className="mt-2 text-lg text-slate-600">
                শুধু admin-এর page। Product থাকা category মোছা যাবে না — আগে product সরাতে হবে।
            </p>

            {typeof toast === 'string' && (
                <p className="mt-6 max-w-xl rounded-xl bg-teal-50 px-4 py-3 font-medium text-teal-800">
                    {toast}
                </p>
            )}

            <Form
                action="/admin/categories"
                method="post"
                className="mt-8 flex max-w-xl items-start gap-3 rounded-2xl bg-white p-6 shadow-sm"
            >
                {({ errors, processing }) => (
                    <>
                        <div className="flex-1">
                            <label htmlFor="name" className="font-medium">নতুন category-র নাম</label>
                            <input
                                id="name"
                                name="name"
                                className="mt-1 w-full rounded-lg border border-slate-300 px-3 py-2"
                            />
                            {errors.name && <p className="mt-1 text-sm text-red-600">{errors.name}</p>}
                        </div>
                        <button
                            type="submit"
                            disabled={processing}
                            className="mt-7 rounded-lg bg-slate-900 px-5 py-2.5 font-medium text-white hover:bg-teal-700 disabled:opacity-50"
                        >
                            তৈরি করুন
                        </button>
                    </>
                )}
            </Form>

            <div className="mt-8 space-y-3">
                {categories.map((category) => (
                    <div
                        key={category.id}
                        className="flex flex-wrap items-center gap-3 rounded-2xl bg-white p-4 shadow-sm"
                    >
                        <span className="w-48 font-semibold">{category.name}</span>
                        <span className="text-sm text-slate-500">{category.products_count}টি product</span>
                        <Form
                            action={`/admin/categories/${category.id}/update`}
                            method="post"
                            className="flex items-center gap-2"
                        >
                            <input
                                name="name"
                                defaultValue={category.name}
                                aria-label={`${category.name} নতুন নাম`}
                                className="rounded-lg border border-slate-300 px-3 py-1.5"
                            />
                            <button
                                type="submit"
                                className="rounded-lg bg-teal-700 px-4 py-1.5 font-medium text-white hover:bg-teal-600"
                            >
                                নাম বদল
                            </button>
                        </Form>
                        <Form
                            action={`/admin/categories/${category.id}/delete`}
                            method="post"
                            onSubmit={(event) => {
                                if (!window.confirm(`${category.name} category মুছবেন?`)) {
                                    event.preventDefault();
                                }
                            }}
                        >
                            <button
                                type="submit"
                                className="rounded-lg bg-red-700 px-4 py-1.5 font-medium text-white hover:bg-red-600"
                            >
                                মুছুন
                            </button>
                        </Form>
                    </div>
                ))}
            </div>
        </ShopLayout>
    );
}
