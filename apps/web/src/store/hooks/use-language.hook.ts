import { LanguageActions, type Language } from '../language.state'
import { useAppDispatch, useAppSelector } from '../store'

export function useLanguage() {
	const language = useAppSelector((state) => state.language)
	const dispatch = useAppDispatch()

	function setLanguage(lang: Language) {
		void dispatch(LanguageActions.setLanguage(lang))
	}

	function clearLanguage() {
		void dispatch(LanguageActions.clearLanguage())
	}

	return [language, { setLanguage, clearLanguage }] as const
}
