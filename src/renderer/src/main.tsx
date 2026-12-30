import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import { App } from './App'
import { initPersistence } from './lib/persistence'
import { installKeybindings } from './lib/keybindings'
import 'katex/dist/katex.min.css'
import './styles.css'

// Load the workspace from disk and mirror every change back (debounced).
initPersistence()
// Global shortcut layer: single source of truth for every binding.
installKeybindings()

const container = document.getElementById('root')
if (!container) throw new Error('Root element #root not found')

createRoot(container).render(
  <StrictMode>
    <App />
  </StrictMode>
)
