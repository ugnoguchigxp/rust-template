import React, { useEffect, useState } from 'react';
import { createRoot } from 'react-dom/client';
import './style.css';

import type { User } from './api';
async function api<T>(path:string, init:RequestInit = {}, retried=false):Promise<T> {
  const response = await fetch(path, { ...init, credentials:'include', headers:{'Content-Type':'application/json',...(init.headers||{})} });
  if (response.status === 401 && !retried && path !== '/api/auth/refresh') { const refresh=await fetch('/api/auth/refresh',{method:'POST',credentials:'include'}); if(refresh.ok) return api<T>(path,init,true); }
  if (!response.ok) throw new Error(response.status === 401 ? 'unauthorized' : 'request failed');
  return response.status === 204 ? (undefined as T) : response.json();
}
function App(){ const [user,setUser]=useState<User|null>(null); const [email,setEmail]=useState('admin@example.com'); const [password,setPassword]=useState('password'); const [error,setError]=useState(''); const [loading,setLoading]=useState(true);
  useEffect(()=>{api<User>('/api/auth/me').then(setUser).catch(()=>{}).finally(()=>setLoading(false))},[]);
  async function login(e:React.FormEvent){e.preventDefault();setError('');try{setUser(await api<User>('/api/auth/login',{method:'POST',body:JSON.stringify({email,password})}))}catch{setError('メールアドレスまたはパスワードが正しくありません')}}
  async function logout(){await api('/api/auth/logout',{method:'POST'});setUser(null)}
  if(loading)return <main><p>Loading...</p></main>;
  return <main><header><span className="eyebrow">RUST STANDARD</span><h1>Secure starter</h1><p className="muted">React + Axum + SQLite</p></header>{user?<section className="card"><h2>Welcome, {user.display_name}</h2><p>Signed in as {user.email}</p><p className="badge">{user.role}</p><button onClick={logout}>Log out</button></section>:<form className="card" onSubmit={login}><h2>Sign in</h2><label>Email<input type="email" value={email} onChange={e=>setEmail(e.target.value)} required /></label><label>Password<input type="password" value={password} onChange={e=>setPassword(e.target.value)} required /></label>{error&&<p className="error">{error}</p>}<button>Sign in</button><small>Seed admin: admin@example.com / password</small></form>}</main>}
createRoot(document.getElementById('root')!).render(<React.StrictMode><App /></React.StrictMode>);
