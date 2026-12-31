import { render } from 'preact';
import './styles/tokens.css';
import './styles/app.css';
import './styles/states.css';
import './styles/badges.css';
import './styles/cards.css';
import './styles/detail.css';
import './styles/palette.css';
import './styles/sheet.css';
import './styles/sidebar.css';
import './styles/desktop.css';
import { App } from './App';

const root = document.getElementById('app');
if (root) {
  render(<App />, root);
}
