import type { Language } from '@/store/language.state'

export function browserLanguage(): Language {
	return window.navigator.language.startsWith('it') ? 'it' : 'en'
}
