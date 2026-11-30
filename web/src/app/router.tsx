import { createBrowserRouter } from 'react-router';
import { CatalogScreen } from '../surfaces/catalog/CatalogScreen';
import { LoginScreen } from '../surfaces/login/LoginScreen';
import { SetupScreen } from '../surfaces/setup/SetupScreen';
import { PosScreen } from '../surfaces/pos/PosScreen';
import { WaiterScreen } from '../surfaces/waiter/WaiterScreen';

function Placeholder({ title }: { title: string }) {
  return (
    <main style={{ padding: 24, fontFamily: 'system-ui' }}>
      <h1>{title}</h1>
      <p>Rust web scaffold.</p>
    </main>
  );
}

/**
 * Route table shared by the browser router and the tests (via memory router).
 * `/admin` hosts the catalog console; `/catalog` is a convenient alias.
 * `/pos`, `/waiter` and `/kds` stay placeholders until their phases land.
 */
export const routes = [
  { path: '/', element: <Placeholder title="Restaurant OS (Rust)" /> },
  { path: '/setup', element: <SetupScreen /> },
  { path: '/login', element: <LoginScreen /> },
  { path: '/admin', element: <CatalogScreen /> },
  { path: '/catalog', element: <CatalogScreen /> },
  { path: '/pos', element: <PosScreen /> },
  { path: '/waiter', element: <WaiterScreen /> },
  { path: '/kds', element: <Placeholder title="Kitchen Display" /> },
];

export const router = createBrowserRouter(routes);
