import { createBrowserRouter } from 'react-router';
import { LoginScreen } from '../surfaces/login/LoginScreen';
import { SetupScreen } from '../surfaces/setup/SetupScreen';

function Placeholder({ title }: { title: string }) {
  return (
    <main style={{ padding: 24, fontFamily: 'system-ui' }}>
      <h1>{title}</h1>
      <p>Rust web scaffold.</p>
    </main>
  );
}

export const router = createBrowserRouter([
  { path: '/', element: <Placeholder title="Restaurant OS (Rust)" /> },
  { path: '/setup', element: <SetupScreen /> },
  { path: '/login', element: <LoginScreen /> },
]);
