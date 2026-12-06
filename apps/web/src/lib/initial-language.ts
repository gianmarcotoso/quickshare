import type { Language } from '@/store/language.state'
import { browserLanguage } from './browser-language'

export const LANGUAGE_STORAGE_KEY = 'language'

export function initialLanguage(): Language {
	const saved = localStorage.getItem(LANGUAGE_STORAGE_KEY)

	return saved === 'it' || saved === 'en' ? saved : browserLanguage()
}
