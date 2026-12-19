import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';
import { useEcho } from '@laravel/echo-react';
import { useEffect, useState } from 'react';

interface AuthUser {
    id: number;
    name: string;
    role: string;
}

// Class 20: navigation role অনুযায়ী বদলায় — guest দেখে Login/Register,
// customer দেখে Dashboard/Logout, admin তার উপর Categories/Add Product।
// মনে রাখবেন: button লুকানো নিরাপত্তা নয়, আসল পাহারা server-এর middleware-এ।
export default function ShopLayout({ shopName, children }: { shopName: string; children: ReactNode }) {
    const { auth, cartCount, unreadNotifications } = usePage().props as unknown as {
        auth?: { user: AuthUser | null };
        cartCount?: number;
        unreadNotifications?: number;
    };
    const user = auth?.user ?? null;
    // Class 31: unread সংখ্যা সঙ্গে সঙ্গে বদলায় — নিজের private channel users.{id}।
    const [unread, setUnread] = useState(unreadNotifications ?? 0);
    useEffect(() => setUnread(unreadNotifications ?? 0), [unreadNotifications]);
    // Guest কোনো channel শোনে না — শুধু login করা user নিজেরটা শোনে।
    return (
        <>
            {user && <UnreadListener userId={user.id} onUnread={setUnread} />}
            <div className="min-h-screen bg-slate-100 font-sans text-slate-900">
            <header className="bg-slate-900 text-white">
                <div className="mx-auto flex max-w-6xl flex-wrap items-center justify-between gap-3 px-6 py-4">
                    <Link href="/" className="text-2xl font-bold">{shopName}</Link>
                    <nav className="flex flex-wrap items-center gap-5 text-sm">
                        <Link href="/" className="hover:text-teal-300">Home</Link>
                        <Link href="/shop" className="hover:text-teal-300">Shop</Link>
                        {/* Class 24: আসল session cart, সংখ্যা shared prop থেকে */}
                        <Link href="/cart" className="hover:text-teal-300">
                            Cart ({cartCount ?? 0})
                        </Link>
                        {user?.role === 'admin' && (
                            <>
                                <Link href="/admin/products" className="hover:text-teal-300">Products</Link>
                                <Link href="/admin/categories" className="hover:text-teal-300">Categories</Link>
                                {/* Class 27: admin order পরিচালনা ও বিক্রির হিসাব */}
                                <Link href="/admin/orders" className="hover:text-teal-300">Orders</Link>
                                <Link href="/admin/stats" className="hover:text-teal-300">হিসাব</Link>
                                <Link href="/products/create" className="hover:text-teal-300">Add Product</Link>
                            </>
                        )}
                        {user ? (
                            <>
                                {/* Class 26: নিজের order তালিকা */}
                                <Link href="/my-orders" className="hover:text-teal-300">আমার Order</Link>
                                {/* Class 29: unread notification সংখ্যা shared prop থেকে */}
                                <Link href="/notifications" className="hover:text-teal-300">
                                    Notification ({unread})
                                </Link>
                                <Link href="/dashboard" className="hover:text-teal-300">
                                    {user.name} ({user.role})
                                </Link>
                                <Form action="/logout" method="post">
                                    <button type="submit" className="hover:text-teal-300">Logout</button>
                                </Form>
                            </>
                        ) : (
                            <>
                                <Link href="/login" className="hover:text-teal-300">Login</Link>
                                <Link href="/register" className="hover:text-teal-300">Register</Link>
                            </>
                        )}
                        <span className="rounded-full bg-amber-100 px-3 py-1 font-medium text-amber-900">Demo data</span>
                    </nav>
                </div>
            </header>
            <main className="mx-auto max-w-6xl px-6 py-10">{children}</main>
            <footer className="border-t border-slate-200 bg-white">
                <div className="mx-auto max-w-6xl px-6 py-5 text-sm text-slate-500">
                    {shopName} — Laravel Rust + Inertia + React demo shop (সব product নমুনা data)
                </div>
            </footer>
        </div>
        </>
    );
}

// Class 31: শুধু login করা user-এর জন্য — guest-এ এই component-ই বসে না।
function UnreadListener({ userId, onUnread }: { userId: number; onUnread: (n: number) => void }) {
    useEcho<{ unread_count: number }>(`users.${userId}`, 'OrderStatusChanged', (event) =>
        onUnread(event.unread_count),
    );
    return null;
}
