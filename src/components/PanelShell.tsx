import type {ReactNode} from 'react';
export function PanelShell({children,module}:{children:ReactNode;module?:string}){return <main className="panel" data-module={module}>{children}</main>}
