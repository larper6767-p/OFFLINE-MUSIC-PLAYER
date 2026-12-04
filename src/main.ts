import { mount } from 'svelte';
import App from './App.svelte';
import { applyCachedTheme } from './lib/themes/loader';
import './app.css';

// Apply the last theme before mounting so the first paint uses the right palette.
applyCachedTheme();

const target = document.getElementById('app');
if (!target) {
  throw new Error('App root element #app was not found');
}

const app = mount(App, { target });

export default app;
