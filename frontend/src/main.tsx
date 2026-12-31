import { render } from 'preact';
import './styles/tokens.css';
import './styles/app.css';
import './styles/cards.css';
import './styles/palette.css';
import './styles/desktop.css';
import { App } from './App';

const root = document.getElementById('app');
if (root) {
  render(<App />, root);
}
