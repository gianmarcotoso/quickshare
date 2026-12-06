import { acceptPortal, useGetPortal } from '@/api/client/portal/portal'
import { AppVersion } from '@/components/app-version'
import { Header } from '@/components/header'
import { Alert, AlertDescription, AlertTitle } from '@/components/ui/alert'
import { Button } from '@/components/ui/button'
import { copyText } from '@/lib/copy-text'
import { errorMessage } from '@/lib/error-message'
import { CircleCheck, Copy, Link2Off, Loader2, TriangleAlert } from 'lucide-react'
import { useState } from 'react'
import toast from 'react-hot-toast'
import { useTranslation } from 'react-i18next'

export function PortalPage() {
	const { t } = useTranslation()
	const portal = useGetPortal()
	const [copied, setCopied] = useState<boolean | null>(null)

	async function copy(url: string) {
		setCopied(await copyText(url))
		await acceptPortal().catch((error: unknown) => toast.error(errorMessage(error, t('portal.acceptError'))))
	}

	return (
		<div className="mx-auto flex min-h-svh w-full max-w-2xl flex-col gap-6 px-4 pb-6">
			<Header />

			{portal.isPending ? (
				<Loader2 className="text-muted-foreground mx-auto size-6 animate-spin" />
			) : portal.isError ? (
				<Alert variant="destructive">
					<Link2Off />
					<AlertTitle>{t('portal.unavailableTitle')}</AlertTitle>
					<AlertDescription>{errorMessage(portal.error, t('portal.unavailableDescription'))}</AlertDescription>
				</Alert>
			) : (
				<section className="flex flex-col gap-4">
					<h2 className="text-lg font-semibold">{t('portal.title')}</h2>
					<p className="text-muted-foreground">{t('portal.description')}</p>
					<p className="bg-card rounded-xl border p-4 font-mono text-sm break-all select-all">{portal.data.url}</p>
					<Button size="lg" onClick={() => copy(portal.data.url)}>
						<Copy /> {t('portal.copy')}
					</Button>

					{copied === true && (
						<Alert variant="success">
							<CircleCheck />
							<AlertTitle>{t('portal.copiedTitle')}</AlertTitle>
							<AlertDescription>{t('portal.copiedDescription')}</AlertDescription>
						</Alert>
					)}
					{copied === false && (
						<Alert variant="warning">
							<TriangleAlert />
							<AlertTitle>{t('portal.copyFailedTitle')}</AlertTitle>
							<AlertDescription>{t('portal.copyFailedDescription')}</AlertDescription>
						</Alert>
					)}
				</section>
			)}

			<AppVersion className="mt-auto text-center" />
		</div>
	)
}
