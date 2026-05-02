import { useState, useEffect } from 'react';
import { Button } from '../../ui/button';
import { Check } from '../../icons';
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '../../ui/dialog';
import { errorMessage } from '../../../utils/conversionUtils';
import { defineMessages, useIntl } from '../../../i18n';

const i18n = defineMessages({
  dialogTitle: {
    id: 'cognixhintsModal.dialogTitle',
    defaultMessage: 'Configure Project Hints (.cognixhints)',
  },
  dialogDescription: {
    id: 'cognixhintsModal.dialogDescription',
    defaultMessage:
      'Provide additional context about your project to improve communication with Cognix',
  },
  helpText1: {
    id: 'cognixhintsModal.helpText1',
    defaultMessage:
      '.cognixhints is a text file used to provide additional context about your project and improve the communication with Cognix.',
  },
  helpText2: {
    id: 'cognixhintsModal.helpText2',
    defaultMessage:
      "Please make sure {bold} extension is enabled in the extensions page. This extension is required to use .cognixhints. You'll need to restart your session for .cognixhints updates to take effect.",
  },
  helpText3: {
    id: 'cognixhintsModal.helpText3',
    defaultMessage: 'See {link} for more information.',
  },
  helpTextLink: {
    id: 'cognixhintsModal.helpTextLink',
    defaultMessage: 'using .cognixhints',
  },
  errorReading: {
    id: 'cognixhintsModal.errorReading',
    defaultMessage: 'Error reading .cognixhints file: {error}',
  },
  fileFound: {
    id: 'cognixhintsModal.fileFound',
    defaultMessage: '.cognixhints file found at: {filePath}',
  },
  fileCreating: {
    id: 'cognixhintsModal.fileCreating',
    defaultMessage: 'Creating new .cognixhints file at: {filePath}',
  },
  placeholder: {
    id: 'cognixhintsModal.placeholder',
    defaultMessage: 'Enter project hints here...',
  },
  savedSuccessfully: {
    id: 'cognixhintsModal.savedSuccessfully',
    defaultMessage: 'Saved successfully',
  },
  close: {
    id: 'cognixhintsModal.close',
    defaultMessage: 'Close',
  },
  saving: {
    id: 'cognixhintsModal.saving',
    defaultMessage: 'Saving...',
  },
  save: {
    id: 'cognixhintsModal.save',
    defaultMessage: 'Save',
  },
  failedToAccess: {
    id: 'cognixhintsModal.failedToAccess',
    defaultMessage: 'Failed to access .cognixhints file',
  },
  failedToSave: {
    id: 'cognixhintsModal.failedToSave',
    defaultMessage: 'Failed to save .cognixhints file',
  },
  developer: {
    id: 'cognixhintsModal.developer',
    defaultMessage: 'Developer',
  },
});

const HelpText = () => {
  const intl = useIntl();

  return (
    <div className="text-sm flex-col space-y-4 text-text-secondary">
      <p>{intl.formatMessage(i18n.helpText1)}</p>
      <p>
        {intl.formatMessage(i18n.helpText2, {
          bold: <span className="font-bold">{intl.formatMessage(i18n.developer)}</span>,
        })}
      </p>
      <p>
        {intl.formatMessage(i18n.helpText3, {
          link: (
            <Button
              variant="link"
              className="text-blue-500 hover:text-blue-600 p-0 h-auto"
              onClick={() =>
                window.open(
                  'https://cognix-docs.ai/docs/guides/using-cognixhints/',
                  '_blank'
                )
              }
            >
              {intl.formatMessage(i18n.helpTextLink)}
            </Button>
          ),
        })}
      </p>
    </div>
  );
};

const ErrorDisplay = ({ error }: { error: Error }) => {
  const intl = useIntl();

  return (
    <div className="text-sm text-text-secondary">
      <div className="text-red-600">
        {intl.formatMessage(i18n.errorReading, { error: errorMessage(error) })}
      </div>
    </div>
  );
};

const FileInfo = ({ filePath, found }: { filePath: string; found: boolean }) => {
  const intl = useIntl();

  return (
    <div className="text-sm font-medium mb-2">
      {found ? (
        <div className="text-green-600">
          <Check className="w-4 h-4 inline-block" />{' '}
          {intl.formatMessage(i18n.fileFound, { filePath })}
        </div>
      ) : (
        <div>{intl.formatMessage(i18n.fileCreating, { filePath })}</div>
      )}
    </div>
  );
};

const getCognixhintsFile = async (filePath: string) => await window.electron.readFile(filePath);

interface CognixhintsModalProps {
  directory: string;
  setIsCognixhintsModalOpen: (isOpen: boolean) => void;
}

export const CognixhintsModal = ({ directory, setIsCognixhintsModalOpen }: CognixhintsModalProps) => {
  const intl = useIntl();
  const cognixhintsFilePath = `${directory}/.cognixhints`;
  const [cognixhintsFile, setCognixhintsFile] = useState<string>('');
  const [cognixhintsFileFound, setCognixhintsFileFound] = useState<boolean>(false);
  const [cognixhintsFileReadError, setCognixhintsFileReadError] = useState<string>('');
  const [isSaving, setIsSaving] = useState(false);
  const [saveSuccess, setSaveSuccess] = useState(false);

  useEffect(() => {
    const fetchCognixhintsFile = async () => {
      try {
        const { file, error, found } = await getCognixhintsFile(cognixhintsFilePath);
        setCognixhintsFile(file);
        setCognixhintsFileFound(found);
        setCognixhintsFileReadError(found && error ? error : '');
      } catch (error) {
        console.error('Error fetching .cognixhints file:', error);
        setCognixhintsFileReadError(intl.formatMessage(i18n.failedToAccess));
      }
    };
    if (directory) fetchCognixhintsFile();
  }, [directory, cognixhintsFilePath, intl]);

  const writeFile = async () => {
    setIsSaving(true);
    setSaveSuccess(false);
    try {
      await window.electron.writeFile(cognixhintsFilePath, cognixhintsFile);
      setSaveSuccess(true);
      setCognixhintsFileFound(true);
      setTimeout(() => setSaveSuccess(false), 3000);
    } catch (error) {
      console.error('Error writing .cognixhints file:', error);
      setCognixhintsFileReadError(intl.formatMessage(i18n.failedToSave));
    } finally {
      setIsSaving(false);
    }
  };

  return (
    <Dialog open={true} onOpenChange={(open) => setIsCognixhintsModalOpen(open)}>
      <DialogContent className="w-[80vw] max-w-[80vw] sm:max-w-[80vw] max-h-[90vh] flex flex-col">
        <DialogHeader>
          <DialogTitle>{intl.formatMessage(i18n.dialogTitle)}</DialogTitle>
          <DialogDescription>{intl.formatMessage(i18n.dialogDescription)}</DialogDescription>
        </DialogHeader>

        <div className="flex-1 overflow-y-auto space-y-4 pt-2 pb-4">
          <HelpText />

          <div>
            {cognixhintsFileReadError ? (
              <ErrorDisplay error={new Error(cognixhintsFileReadError)} />
            ) : (
              <div className="space-y-2">
                <FileInfo filePath={cognixhintsFilePath} found={cognixhintsFileFound} />
                <textarea
                  value={cognixhintsFile}
                  className="w-full h-80 border rounded-md p-2 text-sm resize-none bg-background-primary text-text-primary border-border-primary focus:outline-none focus:ring-2 focus:ring-blue-500"
                  onChange={(event) => setCognixhintsFile(event.target.value)}
                  placeholder={intl.formatMessage(i18n.placeholder)}
                />
              </div>
            )}
          </div>
        </div>

        <DialogFooter>
          {saveSuccess && (
            <span className="text-green-600 text-sm flex items-center gap-1 mr-auto">
              <Check className="w-4 h-4" />
              {intl.formatMessage(i18n.savedSuccessfully)}
            </span>
          )}
          <Button variant="outline" onClick={() => setIsCognixhintsModalOpen(false)}>
            {intl.formatMessage(i18n.close)}
          </Button>
          <Button onClick={writeFile} disabled={isSaving}>
            {isSaving ? intl.formatMessage(i18n.saving) : intl.formatMessage(i18n.save)}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
};
