import { queryClient } from '@/core/http'
import { store } from '@/store/store'
import { QueryClientProvider } from '@tanstack/react-query'
import { Toaster } from 'react-hot-toast'
import { Provider } from 'react-redux'
import { ThemeProvider } from '@/contexts/theme-provider'
import { UploadsPage } from '@/app/features/uploads/uploads.page'
import { PortalPage } from '@/app/features/portal/portal.page'
import { AppConfig } from '@/core/app-config'

export function Root() {
	return (
		<QueryClientProvider client={queryClient}>
			<ThemeProvider>
				<Provider store={store}>
					{AppConfig.Portal ? <PortalPage /> : <UploadsPage />}
					<Toaster />
				</Provider>
			</ThemeProvider>
		</QueryClientProvider>
	)
}
