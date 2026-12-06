export async function copyText(text: string): Promise<boolean> {
	if (window.isSecureContext && navigator.clipboard) {
		return navigator.clipboard.writeText(text).then(
			() => true,
			() => false,
		)
	}

	const field = document.createElement('textarea')
	field.value = text
	field.readOnly = true
	field.className = 'fixed opacity-0'
	document.body.append(field)
	field.select()
	field.setSelectionRange(0, text.length)

	const copied = document.execCommand('copy')
	field.remove()

	return copied
}
