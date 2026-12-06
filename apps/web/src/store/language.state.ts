import { i18n } from '@/core/i18n'
import { browserLanguage } from '@/lib/browser-language'
import { initialLanguage, LANGUAGE_STORAGE_KEY } from '@/lib/initial-language'
import { createAsyncThunk, createSlice, type PayloadAction } from '@reduxjs/toolkit'

export type Language = 'it' | 'en'

export const languageState = createSlice({
	name: 'language',
	initialState: initialLanguage(),
	reducers: {
		set: (_state, action: PayloadAction<Language>) => action.payload,
	},
})

const setLanguage = createAsyncThunk('language/setLanguage', async (language: Language, { dispatch }) => {
	localStorage.setItem(LANGUAGE_STORAGE_KEY, language)
	await i18n.changeLanguage(language)
	dispatch(languageState.actions.set(language))
})

const clearLanguage = createAsyncThunk('language/clearLanguage', async (_, { dispatch }) => {
	localStorage.removeItem(LANGUAGE_STORAGE_KEY)
	const language = browserLanguage()
	await i18n.changeLanguage(language)
	dispatch(languageState.actions.set(language))
})

export const LanguageActions = {
	setLanguage,
	clearLanguage,
}
