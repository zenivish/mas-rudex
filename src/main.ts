import { mount } from 'svelte';
import App from './Gate.svelte';
import './styles/global.css';

mount(App, { target: document.getElementById('app')! });
